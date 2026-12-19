use chrono::NaiveDate;
use dioxus::prelude::*;
use dioxus_i18n::t;
use serde::{Deserialize, Serialize};

use crate::{
    app::AppContext,
    components::{
        Badge, BadgeVariant, Button, ButtonIcon, ButtonVariant, InputLayout, MultiInput,
        Notification, SelectOption, icons::{PlusIcon, TrashIcon},
    },
    features::contracts::{
        edit::{ContractDraft, ContractFormId},
        models::{
            BillingCycle, BillingSchedule, BillingSchedules, TermDeadlines, TermDuration,
            currency_symbol, format_billing_amount, format_decimal_amount, parse_date,
        },
        store::ContractStore,
    },
};

use super::{FormCardAction, FormField, new_ids, optional_date, optional_text};

const CYCLES: [(BillingCycle, &str); 4] = [
    (BillingCycle::Monthly, "monthly"),
    (BillingCycle::Quarterly, "quarterly"),
    (BillingCycle::SemiAnnual, "semi_annual"),
    (BillingCycle::Yearly, "yearly"),
];

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub(in crate::features::contracts) struct BillingSchedulesDraft(Vec<BillingScheduleDraft>);

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct BillingScheduleDraft {
    id: Option<String>,
    amount: String,
    currency: String,
    billing_cycle: Option<BillingCycle>,
    valid_from: Option<String>,
    change_reason: String,
    next_billing_date: Option<String>,
    payment_method: String,
}

impl BillingScheduleDraft {
    fn new(currency: &str) -> Self {
        Self {
            id: None,
            amount: String::new(),
            currency: currency.to_string(),
            billing_cycle: None,
            valid_from: None,
            change_reason: String::new(),
            next_billing_date: None,
            payment_method: String::new(),
        }
    }
}

impl From<&BillingSchedules> for BillingSchedulesDraft {
    fn from(schedules: &BillingSchedules) -> Self {
        Self(
            schedules
                .ordered()
                .into_iter()
                .map(|schedule| BillingScheduleDraft {
                    id: Some(schedule.id.clone()),
                    amount: format_decimal_amount(schedule.amount_cents),
                    currency: schedule.currency.clone(),
                    billing_cycle: Some(schedule.billing_cycle),
                    valid_from: Some(schedule.valid_from.clone().unwrap_or_default()),
                    change_reason: schedule.change_reason.clone().unwrap_or_default(),
                    next_billing_date: Some(schedule.next_billing_date.clone().unwrap_or_default()),
                    payment_method: schedule.payment_method.clone().unwrap_or_default(),
                })
                .collect(),
        )
    }
}

impl BillingScheduleDraft {
    fn billing_cycle(&self, terms: &TermDeadlines, first: bool) -> BillingCycle {
        self.billing_cycle
            .or_else(|| {
                if first {
                    terms
                        .renewal_interval()
                        .and_then(TermDuration::months)
                        .and_then(BillingCycle::from_months)
                } else {
                    None
                }
            })
            .unwrap_or(BillingCycle::Monthly)
    }

    fn valid_from(&self, terms: &TermDeadlines, first: bool) -> String {
        self.valid_from.clone().unwrap_or_else(|| {
            if first {
                terms
                    .start_date
                    .clone()
                    .or_else(|| terms.term_start_date.clone())
                    .unwrap_or_default()
            } else {
                String::new()
            }
        })
    }

    fn next_billing_date(&self, terms: &TermDeadlines, today: NaiveDate, first: bool) -> String {
        self.next_billing_date.clone().unwrap_or_else(|| {
            if first {
                parse_date(&self.valid_from(terms, first))
                    .and_then(|start| {
                        self.billing_cycle(terms, first)
                            .next_payment_from(start, today)
                    })
                    .map(|date| date.to_string())
                    .unwrap_or_default()
            } else {
                String::new()
            }
        })
    }
}

impl BillingSchedulesDraft {
    fn row_mut(&mut self, index: usize, currency: &str) -> &mut BillingScheduleDraft {
        if self.0.is_empty() {
            self.0.push(BillingScheduleDraft::new(currency));
        }
        &mut self.0[index]
    }

    fn add(&mut self, currency: &str) {
        self.row_mut(0, currency);
        let mut row = BillingScheduleDraft::new(&self.0.last().unwrap().currency);
        row.payment_method = self.payment_method().to_owned();
        self.0.push(row);
    }

    pub(in crate::features::contracts) fn payment_method(&self) -> &str {
        self.0
            .iter()
            .find(|row| !row.payment_method.trim().is_empty())
            .map_or("", |row| row.payment_method.as_str())
    }

    fn set_payment_method(&mut self, currency: &str, method: String) {
        self.row_mut(0, currency);
        for row in &mut self.0 {
            row.payment_method.clone_from(&method);
        }
    }

    pub(in crate::features::contracts) fn build(
        &self,
        id: &str,
        terms: &TermDeadlines,
        today: NaiveDate,
    ) -> Result<BillingSchedules, &'static str> {
        let mut ids = new_ids(
            id,
            "billing",
            self.0.iter().filter_map(|row| row.id.as_deref()),
        );
        let mut billing_schedules = Vec::with_capacity(self.0.len());
        let mut previous_start = None;
        for (index, row) in self.0.iter().enumerate() {
            let first = index == 0;
            if first && row.amount.trim().is_empty() {
                continue;
            }
            let amount_cents = amount_cents(&row.amount).ok_or("validation-amount")?;
            let valid_from =
                optional_date(&row.valid_from(terms, first), "validation-price-start")?;
            if !first && valid_from.is_none() {
                return Err("validation-price-start-required");
            }
            if let Some(start) = valid_from.as_deref().and_then(parse_date) {
                if previous_start.is_some_and(|previous| start <= previous) {
                    return Err("validation-price-start-order");
                }
                previous_start = Some(start);
            }
            billing_schedules.push(BillingSchedule {
                id: row
                    .id
                    .clone()
                    .unwrap_or_else(|| ids.next().expect("Billing schedule ID available")),
                contract_id: id.to_string(),
                amount_cents,
                currency: row.currency.clone(),
                billing_cycle: row.billing_cycle(terms, first),
                valid_from,
                change_reason: optional_text(&row.change_reason),
                next_billing_date: optional_date(
                    &row.next_billing_date(terms, today, first),
                    "validation-payment-date",
                )?,
                payment_method: optional_text(&row.payment_method),
            });
        }
        Ok(BillingSchedules { billing_schedules })
    }
}

fn amount_cents(value: &str) -> Option<u64> {
    let (whole, fraction) = value
        .trim()
        .split_once([',', '.'])
        .unwrap_or((value.trim(), ""));
    let whole = whole.parse::<u64>().ok()?;
    let fraction = match fraction.as_bytes() {
        [] => 0,
        [tens @ b'0'..=b'9'] => u64::from(tens - b'0') * 10,
        [tens @ b'0'..=b'9', ones @ b'0'..=b'9'] => {
            u64::from(tens - b'0') * 10 + u64::from(ones - b'0')
        }
        _ => return None,
    };
    whole.checked_mul(100)?.checked_add(fraction)
}

#[component]
pub(in crate::features::contracts) fn SectionBillingSchedules(
    schedules: BillingSchedules,
) -> Element {
    let date_format = use_context::<AppContext>().date_format();
    let today = use_context::<ContractStore>().today();
    let current_id = schedules.current_at(today).map(|term| term.id.as_str());
    let periods = schedules.periods();

    rsx! {
        section { class: "ContractSection BillingSchedule",
            h2 { {t!("costs")} }
            if periods.is_empty() {
                Notification {
                    headline: t!("costs-empty"),
                    description: t!("costs-empty-description"),
                }
            } else {
                ol { class: "BillingSchedule__list",
                    for (term, end) in periods {
                        {
                            let (class, badge) = if term.start_date().is_some_and(|start| start > today) {
                                ("BillingSchedule__item BillingSchedule__item--upcoming", Some((BadgeVariant::Warning, t!("status-pending"))))
                            } else if current_id == Some(term.id.as_str()) {
                                ("BillingSchedule__item BillingSchedule__item--current", Some((BadgeVariant::Success, t!("current"))))
                            } else {
                                ("BillingSchedule__item", None)
                            };
                            let period = match (term.valid_from.as_deref(), end) {
                                (Some(from), Some(to)) => format!("{} – {}", date_format.format_date(from), date_format.display_date(to)),
                                (Some(from), None) => t!("price-period-from", date: date_format.format_date(from)),
                                (None, Some(to)) => t!("price-period-until", date: date_format.display_date(to)),
                                (None, None) => t!("price-start-open"),
                            };
                            rsx! {
                                li { key: "{term.id}", class,
                                    div { class: "BillingSchedule__price",
                                        strong { "{format_billing_amount(term)} · {term.billing_cycle.label()}" }
                                        if let Some((variant, label)) = badge {
                                            Badge { variant, label }
                                        }
                                    }
                                    p { class: "BillingSchedule__period", "{period}" }
                                    if let Some(reason) = term.change_reason.as_deref().filter(|reason| !reason.is_empty()) {
                                        p { class: "BillingSchedule__reason", "{reason}" }
                                    }
                                    if let Some(date) = term.next_billing_date.as_deref() {
                                        p { class: "BillingSchedule__period", {t!("next-payment-date", date: date_format.format_date(date))} }
                                    }
                                    if let Some(method) = term.payment_method.as_deref() {
                                        p { class: "BillingSchedule__period", {t!("payment-method-value", method: method)} }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub(in crate::features::contracts) fn FormBillingSchedules(
    mut draft: Signal<ContractDraft>,
    heading: Option<Element>,
) -> Element {
    let form_id = use_context::<ContractFormId>();
    let today = use_context::<ContractStore>().today();
    let data = draft.read();
    let terms = data.term_deadlines.build(today).unwrap_or_default();
    let currency = use_context::<AppContext>().currency().as_str();
    let empty = [BillingScheduleDraft::new(currency)];
    let schedules = if data.billing_schedules.0.is_empty() {
        &empty[..]
    } else {
        &data.billing_schedules.0[..]
    };

    let render_row = |index: usize, row: &BillingScheduleDraft| {
        let first = index == 0;
        let amount_label = if first { t!("amount") } else { t!("new-amount") };
        let billing_cycle = row.billing_cycle(&terms, first);
        let cycle = CYCLES.iter().find(|(cycle, _)| *cycle == billing_cycle).unwrap().1;
        let valid_from = row.valid_from(&terms, first);
        rsx! {
            fieldset { class: "ContractForm__group",
                aria_label: first.then_some(t!("costs")),
                if !first {
                    legend { {t!("price-increase-index", index: index)} }
                }
                super::FormRow { MultiInput {
                    id: form_id.field(&format!("billing-{index}-amount")),
                    unit_id: form_id.field(&format!("billing-{index}-cycle")),
                    label: amount_label,
                    layout: InputLayout::Inline,
                    unit_label: t!("billing-cycle"),
                    inputmode: "decimal",
                    value: row.amount.clone(),
                    fixed_unit: currency_symbol(&row.currency),
                    unit: cycle,
                    unit_options: CYCLES.map(|(cycle, value)| SelectOption::new(value, cycle.label())).to_vec(),
                    on_value_change: move |value| draft.write().billing_schedules.row_mut(index, currency).amount = value,
                    on_unit_change: move |value| {
                        if let Some((cycle, _)) = CYCLES.into_iter().find(|(_, option)| *option == value) {
                            draft.write().billing_schedules.row_mut(index, currency).billing_cycle = Some(cycle);
                        }
                    },
                }
                if first {
                    p { class: "ContractForm__help", {t!("costs-optional")} }
                }
                }
                FormField {
                    id: format!("billing-{index}-from"), label: t!("valid-from"), input_type: "date",
                    layout: InputLayout::Inline,
                    value: valid_from,
                    on_change: move |value| draft.write().billing_schedules.row_mut(index, currency).valid_from = Some(value),
                }
                if !first {
                    FormField {
                        id: format!("billing-{index}-reason"), label: t!("price-increase-reason"),
                        value: row.change_reason.clone(),
                        on_change: move |value| draft.write().billing_schedules.row_mut(index, currency).change_reason = value,
                    }
                }
                if first {
                    FormField {
                        id: "billing-0-payment", label: t!("payment-method"),
                        layout: InputLayout::Inline,
                        value: data.billing_schedules.payment_method().to_string(),
                        on_change: move |value| draft.write().billing_schedules.set_payment_method(currency, value),
                    }
                }
                if !first && form_id == ContractFormId::Edit {
                    Button {
                        variant: ButtonVariant::IconText(ButtonIcon::Trash),
                        onclick: move |_| { draft.write().billing_schedules.0.remove(index); },
                        {t!("price-increase-remove")}
                    }
                }
            }
        }
    };

    rsx! {
        if form_id == ContractFormId::New {
            div { class: "CreateContract__card",
                {heading.clone()}
                for (index, row) in schedules.iter().enumerate() {
                    if index > 0 {
                        FormCardAction {
                            label: t!("price-increase-remove"),
                            icon: rsx! { TrashIcon {} },
                            danger: true,
                            onclick: move |_| { draft.write().billing_schedules.0.remove(index); },
                        }
                    }
                    {render_row(index, row)}
                }
                FormCardAction {
                    label: t!("price-increase"),
                    icon: rsx! { PlusIcon {} },
                    onclick: move |_| draft.write().billing_schedules.add(currency),
                }
            }
        } else {
            for (index, row) in schedules.iter().enumerate() {
                div { class: "CreateContract__card",
                    if index == 0 { {heading.clone()} }
                    {render_row(index, row)}
                }
            }
            Button {
                variant: ButtonVariant::IconText(ButtonIcon::Plus),
                onclick: move |_| draft.write().billing_schedules.add(currency),
                {t!("price-increase")}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::contracts::mock::seed_contracts;
    use crate::features::contracts::models::{ContractModel, DurationUnit};

    #[test]
    fn editing_amount_preserves_the_saved_currency() {
        let contract = seed_contracts().remove(0);
        let mut schedules = contract.billing_schedules;
        schedules.billing_schedules[0].currency = "CHF".to_string();

        let mut draft = BillingSchedulesDraft::from(&schedules);
        draft.row_mut(0, "USD").amount = "32,10".to_string();

        let saved = draft
            .build(
                &contract.id,
                &contract.term_deadlines,
                crate::features::contracts::models::today(),
            )
            .unwrap();
        assert_eq!(saved.billing_schedules[0].amount_cents, 3210);
        assert_eq!(saved.billing_schedules[0].currency, "CHF");
        draft.add("USD");
        assert_eq!(draft.0[1].currency, "CHF");
    }

    fn date(value: &str) -> NaiveDate {
        parse_date(value).unwrap()
    }

    fn annual_terms() -> TermDeadlines {
        TermDeadlines {
            start_date: Some("2025-03-14".to_string()),
            model: ContractModel::Recurring,
            renewal: Some(TermDuration::new(1, DurationUnit::Years)),
            ..Default::default()
        }
    }

    #[test]
    fn first_price_is_optional_and_uses_contract_suggestions() {
        let terms = annual_terms();
        let today = date("2026-12-17");
        let mut draft = BillingSchedulesDraft::default();
        assert!(
            draft
                .build("contract", &terms, today)
                .unwrap()
                .billing_schedules
                .is_empty()
        );
        let row = draft.row_mut(0, "USD");
        assert_eq!(row.valid_from(&terms, true), "2025-03-14");
        assert_eq!(row.billing_cycle(&terms, true), BillingCycle::Yearly);
        assert_eq!(row.next_billing_date(&terms, today, true), "2027-03-14");
        assert!(
            draft
                .build("contract", &terms, today)
                .unwrap()
                .billing_schedules
                .is_empty()
        );
        draft.row_mut(0, "USD").amount = "120".to_string();
        let saved = draft.build("contract", &terms, today).unwrap();
        let price = &saved.billing_schedules[0];
        assert_eq!(price.amount_cents, 12000);
        assert_eq!(price.currency, "USD");
        assert_eq!(price.billing_cycle, BillingCycle::Yearly);
        assert_eq!(price.valid_from.as_deref(), Some("2025-03-14"));
        assert_eq!(price.next_billing_date.as_deref(), Some("2027-03-14"));
    }

    #[test]
    fn manual_fields_survive_changes_to_contract_terms() {
        let mut terms = annual_terms();
        let today = date("2026-12-17");
        let mut draft = BillingSchedulesDraft::default();
        let row = draft.row_mut(0, "EUR");
        row.amount = "10".to_string();
        row.valid_from = Some("2025-04-01".to_string());
        row.billing_cycle = Some(BillingCycle::Quarterly);
        row.next_billing_date = Some(String::new());
        terms.start_date = Some("2025-12-01".to_string());
        terms.renewal = Some(TermDuration::new(1, DurationUnit::Months));
        let saved = draft.build("contract", &terms, today).unwrap();
        let price = &saved.billing_schedules[0];
        assert_eq!(price.valid_from.as_deref(), Some("2025-04-01"));
        assert_eq!(price.billing_cycle, BillingCycle::Quarterly);
        assert_eq!(price.next_billing_date, None);
    }

    #[test]
    fn subsequent_prices_determine_period_ends_and_current_prices() {
        let terms = annual_terms();
        let today = date("2026-12-17");
        let mut draft = BillingSchedulesDraft::default();
        draft.row_mut(0, "EUR").amount = "120".to_string();
        draft.add("EUR");
        draft.row_mut(1, "EUR").amount = "20".to_string();
        draft.row_mut(1, "EUR").valid_from = Some("2027-02-01".to_string());
        draft.add("EUR");
        draft.row_mut(2, "EUR").amount = "30".to_string();
        draft.row_mut(2, "EUR").valid_from = Some("2028-03-01".to_string());
        let saved = draft.build("contract", &terms, today).unwrap();
        let periods = saved.periods();
        assert_eq!(periods[0].1, Some(date("2027-01-31")));
        assert_eq!(periods[1].1, Some(date("2028-02-29")));
        assert_eq!(periods[2].1, None);
        assert_eq!(saved.current_at(today).unwrap().amount_cents, 12000);
        assert_eq!(
            saved.current_at(date("2027-02-01")).unwrap().amount_cents,
            2000
        );
        assert!(saved.current_at(date("2025-03-13")).is_none());
        draft.0.remove(1);
        let saved = draft.build("contract", &terms, today).unwrap();
        assert_eq!(saved.periods()[0].1, Some(date("2028-02-29")));
    }

    #[test]
    fn additional_price_requires_a_later_start_date() {
        let terms = annual_terms();
        let today = date("2026-12-17");
        let mut draft = BillingSchedulesDraft::default();
        draft.row_mut(0, "EUR").amount = "12".to_string();
        draft.add("EUR");
        draft.row_mut(1, "EUR").amount = "15".to_string();
        assert!(draft.build("contract", &terms, today).is_err());
        draft.row_mut(1, "EUR").valid_from = Some("2025-03-14".to_string());
        assert!(draft.build("contract", &terms, today).is_err());
        draft.row_mut(1, "EUR").valid_from = Some("2025-03-13".to_string());
        assert!(draft.build("contract", &terms, today).is_err());
        draft.row_mut(1, "EUR").valid_from = Some("2025-03-15".to_string());
        assert!(draft.build("contract", &terms, today).is_ok());
    }

    #[test]
    fn shared_payment_method_applies_to_existing_and_new_price_stages() {
        let terms = annual_terms();
        let today = date("2026-12-17");
        let mut draft = BillingSchedulesDraft::default();
        draft.row_mut(0, "EUR").amount = "120".to_string();
        draft.set_payment_method("EUR", "Lastschrift".to_string());
        draft.add("EUR");
        draft.row_mut(1, "EUR").amount = "150".to_string();
        draft.row_mut(1, "EUR").valid_from = Some("2027-03-14".to_string());

        let saved = draft.build("contract", &terms, today).unwrap();
        assert!(
            saved
                .billing_schedules
                .iter()
                .all(|row| { row.payment_method.as_deref() == Some("Lastschrift") })
        );

        draft.set_payment_method("EUR", "Überweisung".to_string());
        let saved = draft.build("contract", &terms, today).unwrap();
        assert!(
            saved
                .billing_schedules
                .iter()
                .all(|row| { row.payment_method.as_deref() == Some("Überweisung") })
        );

        draft.set_payment_method("EUR", String::new());
        let saved = draft.build("contract", &terms, today).unwrap();
        assert!(
            saved
                .billing_schedules
                .iter()
                .all(|row| row.payment_method.is_none())
        );
    }
}
