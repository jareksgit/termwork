use dioxus::prelude::*;

use crate::{
    components::{Button, ButtonVariant, Disclosure, Textarea},
    domain::{format_date, Contract, ContractStatus},
};

use super::TimeLine;

const NOTES_ID: &str = "contract-details-notes";

#[component]
pub(super) fn ContractDetails(
    contract: Contract,
    on_status_change: EventHandler<ContractStatus>,
    on_notes_change: EventHandler<String>,
) -> Element {
    let rule = &contract.cancellation_rule;
    let deadline = rule
        .cancellation_deadline_cached
        .as_deref()
        .map(format_date);
    let mut status_expanded = use_signal(|| false);

    rsx! {
        div { class: "ContractDetails",
            Disclosure {
                label: format!("Vertragsstatus: {}", contract.status.label()),
                expanded: status_expanded(),
                on_toggle: move |expanded| status_expanded.set(expanded),
                div { class: "ContractDetails__statuses", role: "group", aria_label: "Vertragsstatus ändern",
                    for status in ContractStatus::ALL {
                        Button {
                            variant: ButtonVariant::Option,
                            aria_pressed: contract.status == status,
                            onclick: move |_| on_status_change.call(status),
                            span { {status.label()} }
                            if contract.status == status {
                                span { aria_hidden: "true", "✓" }
                            }
                        }
                    }
                }
            }

            section { class: "ContractDetails__box",
                h2 { class: "ContractDetails__deadlineLabel", "Spätester Kündigungstermin" }
                strong { class: "ContractDetails__deadline", "{deadline.as_deref().unwrap_or(\"Nicht hinterlegt\")}" }
                dl { class: "ContractDetails__facts",
                    DetailRow { label: "Vertragsbeginn", value: rule.start_date.as_deref().map(format_date) }
                    DetailRow { label: "Mindestlaufzeit", value: rule.minimum_term_months.map(|months| format!("{months} Monate")) }
                    DetailRow { label: "Kündigungsfrist", value: rule.notice_period_value.map(|period| format!("{period} {}", rule.notice_period_unit.label())) }
                    DetailRow { label: "Automatische Verlängerung", value: rule.auto_renew_months.map(|months| format!("+{months} Monate")) }
                    DetailRow { label: "Vertragsnummer", value: contract.contract_number }
                    DetailRow { label: "Kundennummer", value: contract.customer_number }
                    if let Some(contact) = contract.cancellation_url_or_email {
                        DetailRow { label: "Kontakt für Kündigung", value: Some(contact) }
                    }
                }
            }

            TimeLine { terms: contract.billing_terms }

            section { class: "ContractDetails__box ContractDetails__extras",
                div {
                    h2 { "Fristen-Radar" }
                    for reminder in contract.reminder_rules.iter().filter(|rule| rule.is_enabled) {
                        p { "{reminder.days_before_deadline} Tage vorher · {reminder.channel.label()}" }
                    }
                }
                div {
                    h2 { "Unterlagen" }
                    for document in &contract.documents {
                        p { "{document.title} · {document.doc_type.label()}" }
                    }
                }
            }

            div { class: "ContractDetails__notes",
                label { r#for: NOTES_ID, "Notizen & Besonderheiten" }
                Textarea {
                    id: NOTES_ID,
                    rows: "4",
                    value: contract.notes.as_deref().unwrap_or_default(),
                    on_value_change: on_notes_change,
                }
            }
        }
    }
}

#[component]
fn DetailRow(label: &'static str, #[props(!optional)] value: Option<String>) -> Element {
    rsx! {
        div { class: "ContractDetails__row",
            dt { "{label}" }
            dd { {value.as_deref().unwrap_or("—")} }
        }
    }
}
