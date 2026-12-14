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
    let contract = use_context::<ContractStore>().find(&id);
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
