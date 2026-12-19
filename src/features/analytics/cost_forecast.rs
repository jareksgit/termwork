use std::collections::BTreeMap;

use chrono::{Datelike, Days, Months, NaiveDate};

use crate::features::contracts::models::{parse_date, BillingCycle, Contract, Status};

const MONTH_COUNT: usize = 12;

pub(super) struct CostForecast {
    pub(super) months: [NaiveDate; MONTH_COUNT],
    pub(super) totals: BTreeMap<String, [u128; MONTH_COUNT]>,
    pub(super) estimated_dates: bool,
    pub(super) missing_prices: bool,
    pub(super) unknown_end: bool,
}

pub(super) fn calculate_cost_forecast(contracts: &[Contract], today: NaiveDate) -> CostForecast {
    let first_month = today.with_day(1).expect("First day of month");
    let months = std::array::from_fn(|index| first_month + Months::new(index as u32));
    let end = (first_month + Months::new(MONTH_COUNT as u32))
        .pred_opt()
        .expect("Last day of forecast");
    let mut forecast = CostForecast {
        months,
        totals: BTreeMap::new(),
        estimated_dates: false,
        missing_prices: false,
        unknown_end: false,
    };

    for contract in contracts {
        let contract_start = contract
            .term_deadlines
            .start_date
            .as_deref()
            .and_then(parse_date)
            .or_else(|| contract.term_deadlines.anchor());
        let contract_end = contract
            .term_deadlines
            .end_date
            .as_deref()
            .and_then(parse_date);
        if contract.basics.status == Status::Ended && contract_end.is_none() {
            continue;
        }
        let start = first_month.max(contract_start.unwrap_or(first_month));
        let mut last = end.min(contract_end.unwrap_or(end));
        if contract.basics.status == Status::Ended {
            last = last.min(today);
        }
        if start > last {
            continue;
        }

        forecast.unknown_end |=
            contract.basics.status == Status::Cancelled && contract_end.is_none();
        let periods = contract.billing_schedules.periods();
        forecast.missing_prices |= periods.is_empty();
        let mut previous = None;
        for (schedule, period_end) in periods {
            let cycle = schedule.billing_cycle;
            let valid_from = schedule.start_date();
            let next_billing = schedule.next_billing_date.as_deref().and_then(parse_date);
            // A price change with the same interval keeps the established debit day
            // unless an explicit new payment date is recorded.
            let default_anchor = previous
                .filter(|(previous_cycle, _)| *previous_cycle == cycle)
                .map(|(_, anchor)| anchor)
                .or(valid_from)
                .or(contract_start);
            let anchor = match (default_anchor, next_billing) {
                (Some(anchor), Some(next))
                    if cycle.next_payment_from(anchor, next) == Some(next) =>
                {
                    anchor
                }
                (_, Some(next)) => next,
                (Some(anchor), None) => anchor,
                (None, None) => today,
            };
            previous = Some((cycle, anchor));

            let period_start = start.max(valid_from.unwrap_or(start));
            let period_end = last.min(period_end.unwrap_or(last));
            if period_start > period_end {
                continue;
            }
            forecast.estimated_dates |= next_billing.is_none();

            for (index, month) in forecast.months.iter().enumerate() {
                for date in payments_in_month(cycle, anchor, *month)
                    .filter(|date| *date >= period_start && *date <= period_end)
                {
                    // Include the complete current month for established price stages.
                    // The next recorded debit governs later months and planned prices.
                    let include_current_month = index == 0
                        && contract.basics.status != Status::Pending
                        && (date < today
                            || valid_from
                                .or(contract_start)
                                .is_none_or(|start| start < first_month));
                    if (date < anchor || next_billing.is_some_and(|next| date < next))
                        && !include_current_month
                    {
                        continue;
                    }
                    let totals = forecast
                        .totals
                        .entry(schedule.currency.clone())
                        .or_default();
                    totals[index] += u128::from(schedule.amount_cents);
                }
            }
        }
    }

    if forecast.totals.is_empty() {
        forecast.totals.insert("EUR".to_string(), [0; MONTH_COUNT]);
    }
    forecast
}

fn payments_in_month(
    cycle: BillingCycle,
    anchor: NaiveDate,
    month: NaiveDate,
) -> impl Iterator<Item = NaiveDate> {
    let first = first_payment_in_month(cycle, anchor, month);
    std::iter::successors(first, move |date| {
        date.checked_add_days(Days::new(cycle.fixed_days()?))
            .filter(|date| date.month() == month.month())
    })
}

fn first_payment_in_month(
    cycle: BillingCycle,
    anchor: NaiveDate,
    month: NaiveDate,
) -> Option<NaiveDate> {
    if let Some(interval) = cycle.fixed_days() {
        let days = (anchor - month).num_days().rem_euclid(interval as i64) as u64;
        return month
            .checked_add_days(Days::new(days))
            .filter(|date| date.month() == month.month());
    }
    let interval = cycle.months()?;
    let offset = (month.year() - anchor.year()) * 12 + month.month() as i32 - anchor.month() as i32;
    if offset % interval as i32 != 0 {
        return None;
    }
    // Calculate relative to the original debit day, including shorter months.
    let months = Months::new(offset.unsigned_abs());
    if offset < 0 {
        anchor.checked_sub_months(months)
    } else {
        anchor.checked_add_months(months)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::contracts::models::{
        category_for, Basics, BillingSchedule, BillingSchedules, Details, ReminderRules,
        TermDeadlines,
    };

    fn date(value: &str) -> NaiveDate {
        parse_date(value).unwrap()
    }

    fn schedule(
        amount_cents: u64,
        cycle: BillingCycle,
        valid_from: Option<&str>,
        next_billing: Option<&str>,
    ) -> BillingSchedule {
        BillingSchedule {
            id: valid_from.unwrap_or("price").to_string(),
            contract_id: "contract".to_string(),
            amount_cents,
            currency: "EUR".to_string(),
            billing_cycle: cycle,
            valid_from: valid_from.map(str::to_string),
            change_reason: None,
            next_billing_date: next_billing.map(str::to_string),
            payment_method: None,
        }
    }

    fn contract(status: Status, schedules: Vec<BillingSchedule>) -> Contract {
        Contract {
            id: "contract".to_string(),
            basics: Basics {
                provider_name: "Test".to_string(),
                category: category_for("other").unwrap(),
                status,
            },
            term_deadlines: TermDeadlines::default(),
            billing_schedules: BillingSchedules {
                billing_schedules: schedules,
            },
            details: Details {
                contract_number: None,
                customer_number: None,
                cancellation_url_or_email: None,
                notes: None,
                documents: Vec::new(),
            },
            reminder_rules: ReminderRules {
                uses_defaults: false,
                reminder_rules: Vec::new(),
            },
        }
    }

    #[test]
    fn counts_full_payments_in_their_due_month() {
        let contracts = [
            contract(
                Status::Active,
                vec![schedule(
                    1000,
                    BillingCycle::Monthly,
                    Some("2026-01-01"),
                    None,
                )],
            ),
            contract(
                Status::Active,
                vec![schedule(
                    3000,
                    BillingCycle::Quarterly,
                    Some("2027-01-10"),
                    None,
                )],
            ),
            contract(
                Status::Pending,
                vec![schedule(
                    6000,
                    BillingCycle::SemiAnnual,
                    Some("2027-02-01"),
                    None,
                )],
            ),
            contract(
                Status::Active,
                vec![schedule(
                    12000,
                    BillingCycle::Yearly,
                    Some("2025-12-20"),
                    None,
                )],
            ),
        ];
        let forecast = calculate_cost_forecast(&contracts, date("2026-12-17"));
        assert_eq!(forecast.months[0], date("2026-12-01"));
        assert_eq!(forecast.months[11], date("2027-11-01"));
        assert_eq!(
            forecast.totals["EUR"],
            [13000, 4000, 7000, 1000, 4000, 1000, 1000, 4000, 7000, 1000, 4000, 1000,]
        );
    }

    #[test]
    fn weekly_payments_include_every_debit_and_respect_price_changes() {
        let mut subscription = contract(
            Status::Active,
            vec![
                schedule(
                    100,
                    BillingCycle::Weekly,
                    Some("2026-11-24"),
                    Some("2027-01-05"),
                ),
                schedule(200, BillingCycle::Weekly, Some("2027-01-15"), None),
            ],
        );
        subscription.term_deadlines.end_date = Some("2027-02-10".to_string());
        let forecast = calculate_cost_forecast(&[subscription], date("2026-12-19"));
        assert_eq!(forecast.totals["EUR"][..4], [500, 600, 400, 0]);
    }

    #[test]
    fn four_week_and_thirty_day_cycles_count_actual_debits() {
        let four_week = contract(
            Status::Active,
            vec![schedule(
                100,
                BillingCycle::EveryFourWeeks,
                Some("2027-01-01"),
                None,
            )],
        );
        let thirty_day = contract(
            Status::Active,
            vec![schedule(
                100,
                BillingCycle::EveryThirtyDays,
                Some("2027-01-30"),
                None,
            )],
        );
        let today = date("2027-01-01");
        assert_eq!(
            calculate_cost_forecast(&[four_week], today).totals["EUR"][..3],
            [200, 100, 100]
        );
        assert_eq!(
            calculate_cost_forecast(&[thirty_day], today).totals["EUR"][..3],
            [100, 0, 200]
        );
    }

    #[test]
    fn includes_current_month_even_when_the_next_debit_is_in_january() {
        for next_billing in [
            None,
            Some("2027-01-01"),
            Some("2027-01-05"),
            Some("2027-01-31"),
        ] {
            let subscription = contract(
                Status::Active,
                vec![schedule(
                    99,
                    BillingCycle::Monthly,
                    Some("2025-01-01"),
                    next_billing,
                )],
            );
            let forecast = calculate_cost_forecast(&[subscription], date("2026-12-17"));
            assert_eq!(forecast.totals["EUR"], [99; 12]);
        }
    }

    #[test]
    fn includes_completed_contracts_and_price_stages_in_the_current_month() {
        let mut ended = contract(
            Status::Ended,
            vec![schedule(
                99,
                BillingCycle::Monthly,
                Some("2025-01-01"),
                None,
            )],
        );
        ended.term_deadlines.end_date = Some("2026-12-10".to_string());
        let changed = contract(
            Status::Active,
            vec![
                schedule(
                    100,
                    BillingCycle::Monthly,
                    Some("2025-01-01"),
                    Some("2026-12-01"),
                ),
                schedule(200, BillingCycle::Monthly, Some("2026-12-15"), None),
            ],
        );
        let forecast = calculate_cost_forecast(&[ended, changed], date("2026-12-17"));
        assert_eq!(forecast.totals["EUR"][..2], [199, 200]);
    }

    #[test]
    fn price_changes_keep_the_debit_day_without_double_charging() {
        let mut contract = contract(
            Status::Active,
            vec![
                schedule(2000, BillingCycle::Monthly, Some("2027-03-15"), None),
                schedule(
                    1000,
                    BillingCycle::Monthly,
                    Some("2027-01-31"),
                    Some("2027-02-28"),
                ),
            ],
        );
        let today = date("2027-02-20");
        let forecast = calculate_cost_forecast(&[contract.clone()], today);
        assert_eq!(forecast.totals["EUR"][..3], [1000, 2000, 2000]);
        // The clipped February debit retains the original 31st as its anchor.
        contract.term_deadlines.end_date = Some("2027-03-30".to_string());
        let forecast = calculate_cost_forecast(&[contract], today);
        assert_eq!(forecast.totals["EUR"][..3], [1000, 0, 0]);
    }

    #[test]
    fn honors_explicit_debit_date_and_changed_cycle() {
        let contract = contract(
            Status::Active,
            vec![
                schedule(
                    1000,
                    BillingCycle::Monthly,
                    Some("2027-01-01"),
                    Some("2027-02-05"),
                ),
                schedule(
                    3000,
                    BillingCycle::Quarterly,
                    Some("2027-03-01"),
                    Some("2027-03-20"),
                ),
                schedule(12000, BillingCycle::Yearly, Some("2027-07-01"), None),
            ],
        );
        let forecast = calculate_cost_forecast(&[contract], date("2027-01-01"));
        assert_eq!(
            forecast.totals["EUR"],
            [0, 1000, 3000, 0, 0, 3000, 12000, 0, 0, 0, 0, 0]
        );
    }

    #[test]
    fn respects_contract_start_end_and_status() {
        let mut planned = contract(
            Status::Pending,
            vec![schedule(100, BillingCycle::Monthly, None, None)],
        );
        planned.term_deadlines.start_date = Some("2027-02-05".to_string());
        let mut cancelled = contract(
            Status::Cancelled,
            vec![schedule(
                200,
                BillingCycle::Monthly,
                Some("2026-01-05"),
                None,
            )],
        );
        cancelled.term_deadlines.end_date = Some("2027-03-05".to_string());
        let ended = contract(
            Status::Ended,
            vec![schedule(
                500,
                BillingCycle::Monthly,
                Some("2026-01-01"),
                None,
            )],
        );
        let forecast = calculate_cost_forecast(&[planned, cancelled, ended], date("2027-01-01"));
        assert_eq!(forecast.totals["EUR"][..4], [200, 300, 300, 100]);
    }

    #[test]
    fn keeps_currencies_separate_and_supports_large_totals() {
        let euro = contract(
            Status::Active,
            vec![schedule(u64::MAX, BillingCycle::Monthly, None, None)],
        );
        let mut foreign = contract(
            Status::Cancelled,
            vec![schedule(500, BillingCycle::Yearly, None, None)],
        );
        foreign.billing_schedules.billing_schedules[0].currency = "CHF".to_string();
        let forecast = calculate_cost_forecast(&[euro.clone(), euro, foreign], date("2027-01-01"));
        assert_eq!(forecast.totals["EUR"][0], u128::from(u64::MAX) * 2);
        assert_eq!(forecast.totals["CHF"][..2], [500, 0]);
        assert!(forecast.unknown_end);
        assert!(forecast.estimated_dates);
    }

    #[test]
    fn includes_zero_months_when_no_price_is_known() {
        let forecast =
            calculate_cost_forecast(&[contract(Status::Active, Vec::new())], date("2027-01-01"));
        assert_eq!(forecast.totals["EUR"], [0; 12]);
        assert!(forecast.missing_prices);
    }
}
