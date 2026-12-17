use chrono::NaiveDate;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    components::{
        Badge, BadgeVariant, Button, ButtonIcon, ButtonVariant, Divider, Info, MultiInput,
        SelectOption,
    },
    domain::{
        display_date, format_date, format_decimal_amount, format_euro, parse_date, BillingCycle,
        BillingSchedule, BillingSchedules, TermDeadlines, TermDuration,
    },
    features::contracts::{
        edit::{ContractDraft, ContractFormId, ContractStep},
        store::ContractStore,
    },
};

use super::{new_ids, optional_date, optional_text, ContractSectionHeading, FormField};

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

impl Default for BillingScheduleDraft {
    fn default() -> Self {
        Self {
            id: None,
            amount: String::new(),
            currency: "EUR".to_string(),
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
    fn row_mut(&mut self, index: usize) -> &mut BillingScheduleDraft {
        if self.0.is_empty() {
            self.0.push(BillingScheduleDraft::default());
        }
        &mut self.0[index]
    }

    fn add(&mut self) {
        self.row_mut(0);
        self.0.push(BillingScheduleDraft::default());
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
            let amount_cents = amount_cents(&row.amount).ok_or(
                "Bitte gib einen gültigen Betrag mit höchstens zwei Nachkommastellen ein.",
            )?;
            let valid_from = optional_date(
                &row.valid_from(terms, first),
                "Bitte gib unter „Gültig ab“ ein gültiges Datum ein.",
            )?;
            if !first && valid_from.is_none() {
                return Err("Bitte gib an, ab wann die neuen Kosten gelten.");
            }
            if let Some(start) = valid_from.as_deref().and_then(parse_date) {
                if previous_start.is_some_and(|previous| start <= previous) {
                    return Err("Das Datum unter „Gültig ab“ muss nach dem Beginn der vorherigen Kosten liegen.");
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
                    "Bitte gib ein gültiges Abbuchungsdatum ein.",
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

pub(in crate::features::contracts) fn format_billing_amount(schedule: &BillingSchedule) -> String {
    format_amount(schedule.amount_cents, &schedule.currency)
}

pub(crate) fn format_amount(cents: impl Into<u128>, currency: &str) -> String {
    if currency == "EUR" {
        format_euro(cents)
    } else {
        format!("{} {currency}", format_decimal_amount(cents))
    }
}

#[component]
pub(in crate::features::contracts) fn SectionBillingSchedules(
    schedules: BillingSchedules,
    contract_id: String,
) -> Element {
    let today = use_context::<ContractStore>().today();
    let current_id = schedules.current_at(today).map(|term| term.id.as_str());
    let periods = schedules.periods();

    rsx! {
        section { class: "BillingSchedule",
            ContractSectionHeading { step: ContractStep::BillingSchedules, contract_id }
            if periods.is_empty() {
                Info {
                    headline: "Keine Kosten hinterlegt.",
                    description: "Trage den Betrag und das Zahlungsintervall ein, um deine Vertragskosten zu erfassen.",
                }
            } else {
                ol { class: "BillingSchedule__list",
                    for (term, end) in periods {
                        {
                            let (class, badge) = if term.start_date().is_some_and(|start| start > today) {
                                ("BillingSchedule__item BillingSchedule__item--upcoming", Some((BadgeVariant::Warning, "Geplant")))
                            } else if current_id == Some(term.id.as_str()) {
                                ("BillingSchedule__item BillingSchedule__item--current", Some((BadgeVariant::Success, "Aktuell")))
                            } else {
                                ("BillingSchedule__item", None)
                            };
                            let period = match (term.valid_from.as_deref(), end) {
                                (Some(from), Some(to)) => format!("{} – {}", format_date(from), display_date(to)),
                                (Some(from), None) => format!("Ab {} (unbefristet)", format_date(from)),
                                (None, Some(to)) => format!("Bis {}", display_date(to)),
                                (None, None) => "Startdatum offen".to_string(),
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
                                        p { class: "BillingSchedule__period", "Nächste Abbuchung · {format_date(date)}" }
                                    }
                                    if let Some(method) = term.payment_method.as_deref() {
                                        p { class: "BillingSchedule__period", "Zahlungsart · {method}" }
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
) -> Element {
    let form_id = use_context::<ContractFormId>();
    let today = use_context::<ContractStore>().today();
    let data = draft.read();
    let terms = data.term_deadlines.build(today).unwrap_or_default();
    let empty = [BillingScheduleDraft::default()];
    let schedules = if data.billing_schedules.0.is_empty() {
        &empty[..]
    } else {
        &data.billing_schedules.0[..]
    };

    rsx! {
        for (index, row) in schedules.iter().enumerate() {
            if index > 0 { Divider {} }
            {
                let first = index == 0;
                let amount_label = if first { "Betrag" } else { "Neuer Betrag" };
                let billing_cycle = row.billing_cycle(&terms, first);
                let cycle = CYCLES.iter().find(|(cycle, _)| *cycle == billing_cycle).unwrap().1;
                let valid_from = row.valid_from(&terms, first);
                let next_billing_date = row.next_billing_date(&terms, today, first);
                let show_payment_suggestion = first && row.next_billing_date.is_none() && !next_billing_date.is_empty();
                rsx! {
                    fieldset { class: "ContractForm__group",
                        aria_label: first.then_some("Kosten"),
                        if !first {
                            legend { "Kostenerhöhung {index}" }
                        }
                        MultiInput {
                            id: form_id.field(&format!("billing-{index}-amount")),
                            unit_id: form_id.field(&format!("billing-{index}-cycle")),
                            label: amount_label,
                            unit_label: "Zahlungsintervall",
                            inputmode: "decimal",
                            value: row.amount.clone(),
                            unit: cycle,
                            unit_options: CYCLES.map(|(cycle, value)| SelectOption::new(value, cycle.label())).to_vec(),
                            on_value_change: move |value| draft.write().billing_schedules.row_mut(index).amount = value,
                            on_unit_change: move |value| {
                                if let Some((cycle, _)) = CYCLES.into_iter().find(|(_, option)| *option == value) {
                                    draft.write().billing_schedules.row_mut(index).billing_cycle = Some(cycle);
                                }
                            },
                        }
                        if first {
                            p { class: "ContractForm__help ContractForm__help--attached", "Leer lassen, wenn du noch keine Kosten hinterlegen möchtest." }
                        }
                        div { class: "CreateContract__fieldRow BillingScheduleForm__dates",
                            FormField {
                                id: format!("billing-{index}-from"), label: "Gültig ab", input_type: "date",
                                value: valid_from,
                                on_change: move |value| draft.write().billing_schedules.row_mut(index).valid_from = Some(value),
                            }
                            FormField {
                                id: format!("billing-{index}-next-date"), label: "Nächste Abbuchung", input_type: "date",
                                value: next_billing_date,
                                on_change: move |value| draft.write().billing_schedules.row_mut(index).next_billing_date = Some(value),
                            }
                        }
                        if show_payment_suggestion {
                            p { class: "ContractForm__help ContractForm__help--attached", "Das Abbuchungsdatum ist ein Vorschlag anhand von Beginn und Zahlungsintervall. Passe es bei Bedarf an." }
                        }
                        if !first {
                            FormField {
                                id: format!("billing-{index}-reason"), label: "Grund für die Kostenerhöhung",
                                value: row.change_reason.clone(),
                                on_change: move |value| draft.write().billing_schedules.row_mut(index).change_reason = value,
                            }
                        }
                        FormField {
                            id: format!("billing-{index}-payment"), label: "Zahlungsart",
                            value: row.payment_method.clone(),
                            on_change: move |value| draft.write().billing_schedules.row_mut(index).payment_method = value,
                        }
                        if !first {
                            Button {
                                variant: ButtonVariant::IconText(ButtonIcon::Trash),
                                onclick: move |_| { draft.write().billing_schedules.0.remove(index); },
                                "Kostenerhöhung entfernen"
                            }
                        }
                    }
                }
            }
        }
        Divider {}
        Button {
            variant: ButtonVariant::IconText(ButtonIcon::Plus),
            onclick: move |_| draft.write().billing_schedules.add(),
            "Kostenerhöhung"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ContractModel, DurationUnit};
    use crate::features::contracts::mock::seed_contracts;

    #[test]
    fn editing_amount_preserves_the_saved_currency() {
        let contract = seed_contracts().remove(0);
        let mut schedules = contract.billing_schedules;
        schedules.billing_schedules[0].currency = "CHF".to_string();

        let mut draft = BillingSchedulesDraft::from(&schedules);
        draft.0[0].amount = "32,10".to_string();

        let saved = draft
            .build(
                &contract.id,
                &contract.term_deadlines,
                crate::domain::today(),
            )
            .unwrap();
        assert_eq!(saved.billing_schedules[0].amount_cents, 3210);
        assert_eq!(saved.billing_schedules[0].currency, "CHF");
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
        assert!(draft
            .build("contract", &terms, today)
            .unwrap()
            .billing_schedules
            .is_empty());
        let row = draft.row_mut(0);
        assert_eq!(row.valid_from(&terms, true), "2025-03-14");
        assert_eq!(row.billing_cycle(&terms, true), BillingCycle::Yearly);
        assert_eq!(row.next_billing_date(&terms, today, true), "2027-03-14");
        assert!(draft
            .build("contract", &terms, today)
            .unwrap()
            .billing_schedules
            .is_empty());
        draft.row_mut(0).amount = "120".to_string();
        let saved = draft.build("contract", &terms, today).unwrap();
        let price = &saved.billing_schedules[0];
        assert_eq!(price.amount_cents, 12000);
        assert_eq!(price.billing_cycle, BillingCycle::Yearly);
        assert_eq!(price.valid_from.as_deref(), Some("2025-03-14"));
        assert_eq!(price.next_billing_date.as_deref(), Some("2027-03-14"));
    }

    #[test]
    fn manual_fields_survive_changes_to_contract_terms() {
        let mut terms = annual_terms();
        let today = date("2026-12-17");
        let mut draft = BillingSchedulesDraft::default();
        let row = draft.row_mut(0);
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
        draft.row_mut(0).amount = "120".to_string();
        draft.add();
        draft.row_mut(1).amount = "20".to_string();
        draft.row_mut(1).valid_from = Some("2027-02-01".to_string());
        draft.add();
        draft.row_mut(2).amount = "30".to_string();
        draft.row_mut(2).valid_from = Some("2028-03-01".to_string());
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
        draft.row_mut(0).amount = "12".to_string();
        draft.add();
        draft.row_mut(1).amount = "15".to_string();
        assert!(draft.build("contract", &terms, today).is_err());
        draft.row_mut(1).valid_from = Some("2025-03-14".to_string());
        assert!(draft.build("contract", &terms, today).is_err());
        draft.row_mut(1).valid_from = Some("2025-03-13".to_string());
        assert!(draft.build("contract", &terms, today).is_err());
        draft.row_mut(1).valid_from = Some("2025-03-15".to_string());
        assert!(draft.build("contract", &terms, today).is_ok());
    }
}
