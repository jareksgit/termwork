use dioxus::prelude::*;

use crate::{
    app::Route,
    components::{Button, ButtonLink, ButtonVariant, Dialog, ViewHeading},
    domain::Contract,
};

use super::super::components::{
    SectionBasics, SectionBillingSchedules, SectionDetails, SectionReminderRules,
    SectionTermDeadlines,
};

const TITLE_ID: &str = "contract-details-title";

#[component]
pub(crate) fn ContractDetailView(id: String) -> Element {
    let store = use_context::<Signal<Vec<Contract>>>();
    let contract = store
        .read()
        .iter()
        .find(|contract| contract.id == id)
        .cloned();
    let has_contract = contract.is_some();
    let mut closing = use_signal(|| false);
    let nav = use_navigator();

    rsx! {
        Dialog {
            title_id: TITLE_ID,
            is_closing: closing(),
            on_dismiss: move |_| closing.set(true),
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
                        SectionBasics { basics: contract.basics }
                        SectionTermDeadlines { terms: contract.term_deadlines }
                        SectionBillingSchedules { schedules: contract.billing_schedules }
                        SectionDetails { details: contract.details }
                        SectionReminderRules { rules: contract.reminder_rules }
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
                    if has_contract {
                        ButtonLink {
                            to: Route::ContractEdit { id: Some(id) },
                            variant: ButtonVariant::Primary,
                            "Bearbeiten"
                        }
                    }
                }
            },
        }
    }
}
