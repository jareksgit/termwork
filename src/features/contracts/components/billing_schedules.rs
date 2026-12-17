use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    components::{Badge, BadgeVariant, Button, ButtonVariant, MultiInput, SelectOption},
    domain::{format_date, format_euro, BillingCycle, BillingSchedule, BillingSchedules},
    features::contracts::edit::{ContractDraft, ContractFormId, ContractStep},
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
    billing_cycle: BillingCycle,
    valid_from: String,
    valid_to: String,
    change_reason: String,
    next_billing_date: String,
    payment_method: String,
}

impl Default for BillingScheduleDraft {
    fn default() -> Self {
        Self {
            id: None,
            amount: String::new(),
            currency: "EUR".to_string(),
            billing_cycle: BillingCycle::Monthly,
            valid_from: String::new(),
            valid_to: String::new(),
            change_reason: String::new(),
            next_billing_date: String::new(),
            payment_method: String::new(),
        }
    }
}

impl From<&BillingSchedules> for BillingSchedulesDraft {
    fn from(schedules: &BillingSchedules) -> Self {
        Self(
            schedules
                .billing_schedules
                .iter()
                .map(|schedule| BillingScheduleDraft {
                    id: Some(schedule.id.clone()),
                    amount: decimal_amount(schedule.amount_cents),
                    currency: schedule.currency.clone(),
                    billing_cycle: schedule.billing_cycle,
                    valid_from: schedule.valid_from.clone().unwrap_or_default(),
                    valid_to: schedule.valid_to.clone().unwrap_or_default(),
                    change_reason: schedule.change_reason.clone().unwrap_or_default(),
                    next_billing_date: schedule.next_billing_date.clone().unwrap_or_default(),
                    payment_method: schedule.payment_method.clone().unwrap_or_default(),
                })
                .collect(),
        )
    }
}

impl BillingSchedulesDraft {
    pub(in crate::features::contracts) fn build(
        &self,
        id: &str,
    ) -> Result<BillingSchedules, &'static str> {
        let mut ids = new_ids(
            id,
            "billing",
            self.0.iter().filter_map(|row| row.id.as_deref()),
        );
        let mut billing_schedules = Vec::with_capacity(self.0.len());
        for row in &self.0 {
            let amount_cents = amount_cents(&row.amount).ok_or(
                "Bitte gib einen gültigen Betrag mit höchstens zwei Nachkommastellen ein.",
            )?;
            let valid_from = optional_date(
                &row.valid_from,
                "Bitte gib einen gültigen Beginn für die Preisstufe ein.",
            )?;
            let valid_to = optional_date(
                &row.valid_to,
                "Bitte gib ein gültiges Ende für die Preisstufe ein.",
            )?;
            if let (Some(from), Some(to)) = (&valid_from, &valid_to) {
                if to < from {
                    return Err(
                        "Eine Preisstufe kann erst nach ihrem Beginn oder am selben Tag enden.",
                    );
                }
            }
            billing_schedules.push(BillingSchedule {
                id: row
                    .id
                    .clone()
                    .unwrap_or_else(|| ids.next().expect("Billing schedule ID available")),
                contract_id: id.to_string(),
                amount_cents,
                currency: row.currency.clone(),
                billing_cycle: row.billing_cycle,
                valid_from,
                valid_to,
                change_reason: optional_text(&row.change_reason),
                next_billing_date: optional_date(
                    &row.next_billing_date,
                    "Bitte gib ein gültiges Abbuchungsdatum ein.",
                )?,
                payment_method: optional_text(&row.payment_method),
            });
        }
        Ok(BillingSchedules { billing_schedules })
    }
}

fn decimal_amount(cents: u64) -> String {
    format!("{},{:02}", cents / 100, cents % 100)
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

pub(crate) fn format_amount(cents: u64, currency: &str) -> String {
    if currency == "EUR" {
        format_euro(cents)
    } else {
        format!("{} {currency}", decimal_amount(cents))
    }
}

#[component]
pub(in crate::features::contracts) fn SectionBillingSchedules(
    schedules: BillingSchedules,
    contract_id: String,
) -> Element {
    let mut terms = schedules.billing_schedules;
    let today = use_resource(|| async {
        document::eval(
            r#"
            const now = new Date();
            const month = String(now.getMonth() + 1).padStart(2, "0");
            const day = String(now.getDate()).padStart(2, "0");
            dioxus.send(`${now.getFullYear()}-${month}-${day}`);
            "#,
        )
        .recv::<String>()
        .await
        .ok()
    });
    let day = today();
    let reference_date = day.as_ref().and_then(|date| date.as_deref());
    terms.sort_by(|first, second| first.valid_from.cmp(&second.valid_from));

    rsx! {
        section { class: "BillingSchedule",
            ContractSectionHeading { step: ContractStep::BillingSchedules, contract_id }
            if terms.is_empty() {
                p { "Keine Preisstufen hinterlegt." }
            } else {
                ol { class: "BillingSchedule__list",
                    for term in terms {
                        {
                            let (class, badge) = match (term.valid_from.as_deref(), reference_date) {
                                (Some(from), Some(date)) if from > date => (
                                    "BillingSchedule__item BillingSchedule__item--upcoming",
                                    Some((BadgeVariant::Warning, "Geplant")),
                                ),
                                (Some(_), Some(date)) if term.valid_to.as_deref().is_none_or(|end| end >= date) => (
                                    "BillingSchedule__item BillingSchedule__item--current",
                                    Some((BadgeVariant::Success, "Aktuell")),
                                ),
                                _ => ("BillingSchedule__item", None),
                            };
                            let period = match (term.valid_from.as_deref(), term.valid_to.as_deref()) {
                                (Some(from), Some(to)) => format!("{} – {}", format_date(from), format_date(to)),
                                (Some(from), None) => format!("Ab {} (unbefristet)", format_date(from)),
                                (None, Some(to)) => format!("Bis {}", format_date(to)),
                                (None, None) => "Startdatum offen".to_string(),
                            };
                            rsx! {
                                li { key: "{term.id}", class,
                                    div { class: "BillingSchedule__price",
                                        strong { "{format_billing_amount(&term)} · {term.billing_cycle.label()}" }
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
    let schedules = &draft.read().billing_schedules.0;

    rsx! {
        for (index, row) in schedules.iter().enumerate() {
            {
                let cycle = CYCLES.iter().find(|(cycle, _)| *cycle == row.billing_cycle).unwrap().1;

                rsx! {
                    fieldset { class: "ContractForm__group",
                        legend { "Preisstufe {index + 1}" }
                        MultiInput {
                            id: form_id.field(&format!("billing-{index}-amount")),
                            unit_id: form_id.field(&format!("billing-{index}-cycle")),
                            label: "Betrag",
                            unit_label: "Zahlungsintervall",
                            inputmode: "decimal",
                            value: row.amount.clone(),
                            unit: cycle,
                            unit_options: CYCLES.map(|(cycle, value)| SelectOption::new(value, cycle.label())).to_vec(),
                            on_value_change: move |value| draft.write().billing_schedules.0[index].amount = value,
                            on_unit_change: move |value| {
                                if let Some((cycle, _)) = CYCLES.into_iter().find(|(_, option)| *option == value) {
                                    draft.write().billing_schedules.0[index].billing_cycle = cycle;
                                }
                            },
                        }
                        div { class: "CreateContract__fieldRow",
                            FormField {
                                id: format!("billing-{index}-from"), label: "Gültig ab", input_type: "date",
                                value: row.valid_from.clone(),
                                on_change: move |value| draft.write().billing_schedules.0[index].valid_from = value,
                            }
                            FormField {
                                id: format!("billing-{index}-to"), label: "Gültig bis", input_type: "date",
                                value: row.valid_to.clone(),
                                on_change: move |value| draft.write().billing_schedules.0[index].valid_to = value,
                            }
                        }
                        FormField {
                            id: format!("billing-{index}-reason"), label: "Grund für den Preiswechsel",
                            value: row.change_reason.clone(),
                            on_change: move |value| draft.write().billing_schedules.0[index].change_reason = value,
                        }
                        div { class: "CreateContract__fieldRow",
                            FormField {
                                id: format!("billing-{index}-next-date"), label: "Nächste Abbuchung", input_type: "date",
                                value: row.next_billing_date.clone(),
                                on_change: move |value| draft.write().billing_schedules.0[index].next_billing_date = value,
                            }
                            FormField {
                                id: format!("billing-{index}-payment"), label: "Zahlungsart",
                                value: row.payment_method.clone(),
                                on_change: move |value| draft.write().billing_schedules.0[index].payment_method = value,
                            }
                        }
                        Button {
                            variant: ButtonVariant::Soft,
                            onclick: move |_| { draft.write().billing_schedules.0.remove(index); },
                            "Preisstufe entfernen"
                        }
                    }
                }
            }
        }
        Button {
            variant: ButtonVariant::Soft,
            onclick: move |_| draft.write().billing_schedules.0.push(BillingScheduleDraft::default()),
            "Preisstufe hinzufügen"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::BillingSchedulesDraft;
    use crate::features::contracts::mock::seed_contracts;

    #[test]
    fn editing_amount_preserves_the_saved_currency() {
        let contract = seed_contracts().remove(0);
        let mut schedules = contract.billing_schedules;
        schedules.billing_schedules[0].currency = "CHF".to_string();

        let mut draft = BillingSchedulesDraft::from(&schedules);
        draft.0[0].amount = "32,10".to_string();

        let saved = draft.build(&contract.id).unwrap();
        assert_eq!(saved.billing_schedules[0].amount_cents, 3210);
        assert_eq!(saved.billing_schedules[0].currency, "CHF");
    }
}
