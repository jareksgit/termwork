use dioxus::prelude::*;

use crate::{
    components::{
        app::Dialog,
        base::{Badge, Button, ButtonVariant, Disclosure, Textarea},
    },
    domain::{category_for, format_date, Contract, ContractStatus},
    Route,
};

use super::TimeLine;

const TITLE_ID: &str = "contract-details-title";
const NOTES_ID: &str = "contract-details-notes";

#[component]
pub(crate) fn Details(id: String) -> Element {
    let mut store = use_context::<Signal<Vec<Contract>>>();
    let contract = store
        .read()
        .iter()
        .find(|contract| contract.id == id)
        .cloned();
    let mut closing = use_signal(|| false);
    let nav = use_navigator();
    let notes_contract_id = id.clone();

    rsx! {
        Dialog {
            title_id: TITLE_ID,
            is_closing: closing(),
            on_dismiss: move |_| closing.set(true),
            on_close_animation_end: move |_| {
                nav.replace(Route::Contracts {});
            },
            header: rsx! {
                div { class: "Details__header",
                    div {
                        if let Some(contract) = contract.as_ref() {
                            {
                                let category = category_for(&contract.category_id);
                                rsx! {
                                    Badge { label: category.name, icon: category.icon }
                                    h1 { id: TITLE_ID, "{contract.provider_name}" }
                                }
                            }
                        } else {
                            h1 { id: TITLE_ID, "Vertrag nicht gefunden" }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Icon,
                        aria_label: "Vertragsdetails schließen",
                        onclick: move |_| closing.set(true),
                        "×"
                    }
                }
            },
            content: rsx! {
                if let Some(contract) = contract {
                    ContractDetails {
                        contract,
                        on_status_change: move |status| {
                            if let Some(contract) = store.write().iter_mut().find(|contract| contract.id == id) {
                                contract.status = status;
                            }
                        },
                        on_notes_change: move |notes: String| {
                            if let Some(contract) = store.write().iter_mut().find(|contract| contract.id == notes_contract_id) {
                                contract.notes = (!notes.is_empty()).then_some(notes);
                            }
                        },
                    }
                } else {
                    p { "Dieser Vertrag ist nicht mehr verfügbar." }
                }
            },
            footer: rsx! {
                div { class: "Dialog__actions",
                    Button {
                        variant: ButtonVariant::Soft,
                        onclick: move |_| closing.set(true),
                        "Schließen"
                    }
                }
            },
        }
    }
}

#[component]
fn ContractDetails(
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
        div { class: "Details",
            Disclosure {
                label: format!("Vertragsstatus: {}", contract.status.label()),
                expanded: status_expanded(),
                on_toggle: move |expanded| status_expanded.set(expanded),
                div { class: "Details__statuses", role: "group", aria_label: "Vertragsstatus ändern",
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

            section { class: "Details__box",
                h2 { class: "Details__deadlineLabel", "Spätester Kündigungstermin" }
                strong { class: "Details__deadline", "{deadline.as_deref().unwrap_or(\"Nicht hinterlegt\")}" }
                dl { class: "Details__facts",
                    DetailRow { label: "Vertragsbeginn", value: format_date(&rule.start_date) }
                    DetailRow { label: "Mindestlaufzeit", value: format!("{} Monate", rule.minimum_term_months) }
                    DetailRow { label: "Kündigungsfrist", value: format!("{} {}", rule.notice_period_value, rule.notice_period_unit.label()) }
                    DetailRow { label: "Automatische Verlängerung", value: format!("+{} Monate", rule.auto_renew_months) }
                    DetailRow { label: "Vertragsnummer", value: contract.contract_number.unwrap_or_else(|| "—".to_string()) }
                    DetailRow { label: "Kundennummer", value: contract.customer_number.unwrap_or_else(|| "—".to_string()) }
                }
            }

            TimeLine { terms: contract.billing_terms }

            section { class: "Details__box Details__extras",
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

            div { class: "Details__notes",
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
fn DetailRow(label: &'static str, value: String) -> Element {
    rsx! {
        div { class: "Details__row",
            dt { "{label}" }
            dd { "{value}" }
        }
    }
}
