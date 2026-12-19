use chrono::NaiveDate;
use dioxus_i18n::t;

use crate::features::contracts::models::{parse_date, Contract};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum ContractSort {
    #[default]
    NextCancellation,
    HighestMonthlyCost,
    LowestMonthlyCost,
    Alphabetical,
    RecentlyAdded,
    StartDate,
}

impl ContractSort {
    pub(super) const ALL: [Self; 6] = [
        Self::NextCancellation,
        Self::HighestMonthlyCost,
        Self::LowestMonthlyCost,
        Self::Alphabetical,
        Self::RecentlyAdded,
        Self::StartDate,
    ];

    pub(super) fn label(self) -> String {
        match self {
            Self::NextCancellation => t!("sort-next-cancellation"),
            Self::HighestMonthlyCost => t!("sort-highest-monthly-cost"),
            Self::LowestMonthlyCost => t!("sort-lowest-monthly-cost"),
            Self::Alphabetical => t!("sort-alphabetical"),
            Self::RecentlyAdded => t!("sort-recently-added"),
            Self::StartDate => t!("contract-start"),
        }
    }

    pub(super) fn apply(self, contracts: &mut [Contract], today: NaiveDate, currency: &str) {
        match self {
            Self::NextCancellation => contracts.sort_by_cached_key(|contract| {
                let date = contract
                    .term_deadlines
                    .calculate(today, contract.basics.status)
                    .deadline
                    .filter(|date| *date >= today);
                (date.is_none(), date)
            }),
            Self::HighestMonthlyCost | Self::LowestMonthlyCost => {
                contracts.sort_by_cached_key(|contract| {
                    let term = contract
                        .current_billing_term(today)
                        .or_else(|| contract.billing_schedules.ordered().into_iter().next());
                    let cost = term.map(|term| {
                        let amount =
                            i128::from(term.billing_cycle.monthly_cents(term.amount_cents));
                        let amount = if self == Self::HighestMonthlyCost {
                            -amount
                        } else {
                            amount
                        };
                        (term.currency != currency, term.currency.clone(), amount)
                    });
                    (cost.is_none(), cost)
                });
            }
            Self::Alphabetical => {
                contracts
                    .sort_by_cached_key(|contract| contract.basics.provider_name.to_lowercase());
            }
            Self::RecentlyAdded => {
                // The store appends new contracts and updates existing contracts in place.
                contracts.reverse();
            }
            Self::StartDate => contracts.sort_by_cached_key(|contract| {
                let date = contract
                    .term_deadlines
                    .start_date
                    .as_deref()
                    .and_then(parse_date);
                (date.is_none(), date)
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::contracts::{
        mock::seed_contracts,
        models::{ManualDeadline, Status, TermDeadlines},
    };

    fn ids(contracts: &[Contract]) -> Vec<&str> {
        contracts
            .iter()
            .map(|contract| contract.id.as_str())
            .collect()
    }

    #[test]
    fn upcoming_cancellation_dates_come_before_expired_or_missing_dates() {
        let today = parse_date("2026-12-19").unwrap();
        let mut contracts = seed_contracts();
        for (contract, date) in contracts.iter_mut().zip([
            Some("2026-12-18"),
            Some("2027-01-01"),
            Some("2026-12-19"),
            Some("2026-12-20"),
            None,
            Some("2026-12-20"),
        ]) {
            contract.term_deadlines = TermDeadlines {
                manual_deadline: date.map(|date| ManualDeadline {
                    date: date.to_string(),
                    period_end: None,
                }),
                ..Default::default()
            };
        }
        contracts[3].basics.status = Status::Ended;
        contracts[5].basics.status = Status::Cancelled;

        ContractSort::NextCancellation.apply(&mut contracts, today, "EUR");
        assert_eq!(
            ids(&contracts),
            [
                "c-huk24",
                "c-vattenfall",
                "c-vodafone",
                "c-allianz",
                "c-spotify",
                "c-fitx"
            ]
        );
    }

    #[test]
    fn monthly_costs_normalize_billing_cycles_and_keep_unknown_prices_last() {
        let today = parse_date("2026-12-19").unwrap();
        let mut contracts = seed_contracts();
        contracts[3].billing_schedules.billing_schedules[0].currency = "USD".to_string();
        contracts[4].billing_schedules.billing_schedules.clear();
        contracts[5].billing_schedules.billing_schedules[0].valid_from =
            Some("2027-01-01".to_string());

        ContractSort::HighestMonthlyCost.apply(&mut contracts, today, "EUR");
        assert_eq!(
            ids(&contracts),
            [
                "c-vattenfall",
                "c-huk24",
                "c-vodafone",
                "c-fitx",
                "c-allianz",
                "c-spotify"
            ]
        );

        ContractSort::LowestMonthlyCost.apply(&mut contracts, today, "EUR");
        assert_eq!(
            ids(&contracts),
            [
                "c-fitx",
                "c-vodafone",
                "c-huk24",
                "c-vattenfall",
                "c-allianz",
                "c-spotify"
            ]
        );
    }

    #[test]
    fn name_insertion_order_and_start_date_are_independent() {
        let today = parse_date("2026-12-19").unwrap();
        let mut contracts = seed_contracts();
        contracts[2].term_deadlines.start_date = None;
        contracts[3].basics.provider_name = "allianz".to_string();

        let mut recently_added = contracts.clone();
        ContractSort::RecentlyAdded.apply(&mut recently_added, today, "EUR");
        assert_eq!(
            ids(&recently_added),
            [
                "c-fitx",
                "c-spotify",
                "c-allianz",
                "c-huk24",
                "c-vattenfall",
                "c-vodafone"
            ]
        );

        ContractSort::Alphabetical.apply(&mut contracts, today, "EUR");
        assert_eq!(
            ids(&contracts),
            [
                "c-allianz",
                "c-fitx",
                "c-huk24",
                "c-spotify",
                "c-vattenfall",
                "c-vodafone"
            ]
        );

        ContractSort::StartDate.apply(&mut contracts, today, "EUR");
        assert_eq!(
            ids(&contracts),
            [
                "c-spotify",
                "c-vodafone",
                "c-vattenfall",
                "c-allianz",
                "c-fitx",
                "c-huk24"
            ]
        );
    }
}
