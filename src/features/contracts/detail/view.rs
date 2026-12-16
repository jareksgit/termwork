use dioxus::prelude::*;

use crate::{
    app::Route,
    components::{Button, ButtonVariant, Dialog, ViewHeading},
    features::contracts::store::ContractStore,
};

use super::super::components::{
    SectionBasics, SectionBillingSchedules, SectionDetails, SectionReminderRules,
    SectionTermDeadlines,
};

const TITLE_ID: &str = "contract-details-title";

#[component]
pub(crate) fn ContractDetailView(id: String) -> Element {
    let store = use_context::<ContractStore>();
    let contract = store.find(&id);
    let has_contract = contract.is_some();
    let mut closing = use_signal(|| false);
    let mut confirming_delete = use_signal(|| false);
    let nav = use_navigator();
    let dismiss = use_callback(move |()| {
        if confirming_delete() {
            confirming_delete.set(false);
        } else {
            closing.set(true);
        }
    });

    rsx! {
        Dialog {
            title_id: TITLE_ID,
            is_closing: closing(),
            on_dismiss: dismiss,
            on_close_animation_end: move |_| {
                nav.replace(Route::Contracts {});
            },
            header: rsx! {
                ViewHeading {
                    title_id: TITLE_ID,
                    title: contract.as_ref().map(|contract| contract.basics.provider_name.as_str())
                        .unwrap_or("Vertrag nicht gefunden"),
                }
            },
            content: rsx! {
                if let Some(contract) = contract {
                    div { class: "ContractDetails",
                        SectionBasics { basics: contract.basics, contract_id: id.clone() }
                        SectionTermDeadlines { terms: contract.term_deadlines, contract_id: id.clone() }
                        SectionBillingSchedules { schedules: contract.billing_schedules, contract_id: id.clone() }
                        SectionDetails { details: contract.details, contract_id: id.clone() }
                        SectionReminderRules { rules: contract.reminder_rules, contract_id: id.clone() }
                    }
                } else {
                    p { "Dieser Vertrag ist nicht mehr verfügbar." }
                }
            },
            footer: rsx! {
                if confirming_delete() && has_contract {
                    p { class: "ContractDetails__deletePrompt", role: "alert",
                        "Möchtest du diesen Vertrag endgültig löschen?"
                    }
                }
                div { class: "Dialog__actions ContractDetails__actions",
                    if has_contract {
                        Button {
                            variant: ButtonVariant::DangerText,
                            onclick: move |_| {
                                if closing() {
                                    return;
                                }
                                if store.confirms_deletion() && !confirming_delete() {
                                    confirming_delete.set(true);
                                } else {
                                    store.delete(&id);
                                    nav.replace(Route::Contracts {});
                                }
                            },
                            if confirming_delete() { "Endgültig löschen" } else { "Vertrag löschen" }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Soft,
                        onclick: move |_| dismiss.call(()),
                        if confirming_delete() { "Abbrechen" } else { "Schließen" }
                    }
                }
            },
        }
    }
}
