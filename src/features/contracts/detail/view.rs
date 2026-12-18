use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::Route,
    components::{Button, ButtonIcon, ButtonVariant, Dialog, ViewHeading},
    features::contracts::store::ContractStore,
};

use super::super::components::{
    SectionBasics, SectionBillingSchedules, SectionDetails, SectionReminderRules,
    SectionTermDeadlines,
};

use super::delete_confirmation::DeleteConfirmation;

const TITLE_ID: &str = "contract-details-title";

#[component]
pub(crate) fn ContractDetailView(id: String) -> Element {
    let store = use_context::<ContractStore>();
    let contract = store.find(&id);
    let today = store.today();
    let provider = contract
        .as_ref()
        .map(|contract| contract.basics.provider_name.clone());
    let has_contract = contract.is_some();
    let mut closing = use_signal(|| false);
    let mut confirming_delete = use_signal(|| false);
    let nav = use_navigator();
    let dismiss = use_callback(move |()| {
        if !confirming_delete() {
            closing.set(true);
        }
    });
    let delete_id = id.clone();
    let delete = use_callback(move |()| {
        if !closing() {
            closing.set(true);
            store.delete(&delete_id);
            nav.replace(Route::Contracts {});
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
                    title: provider.clone().unwrap_or_else(|| t!("contract-not-found")),
                }
            },
            content: rsx! {
                if let Some(contract) = contract {
                    {
                        let status = contract.basics.status;
                        let dates = contract.term_deadlines.calculate(today, status);
                        rsx! {
                            div { class: "ContractDetails",
                                SectionBasics { basics: contract.basics, contract_id: id.clone() }
                                SectionTermDeadlines { terms: contract.term_deadlines, contract_id: id.clone(), status, today, dates }
                                SectionBillingSchedules { schedules: contract.billing_schedules, contract_id: id.clone() }
                                SectionDetails { details: contract.details, contract_id: id.clone() }
                                SectionReminderRules { rules: contract.reminder_rules, contract_id: id.clone(), event: dates.upcoming(today), today }
                            }
                        }
                    }
                } else {
                    p { {t!("contract-unavailable")} }
                }
                div { class: if has_contract { "Dialog__actions" } else { "Dialog__actions Dialog__actions--end" },
                    if has_contract {
                        Button {
                            variant: ButtonVariant::IconText(ButtonIcon::Trash),
                            onclick: move |_| {
                                if closing() || confirming_delete() {
                                    return;
                                }
                                confirming_delete.set(true);
                            },
                            {t!("delete-contract")}
                        }
                    }
                    Button {
                        variant: ButtonVariant::Soft,
                        onclick: move |_| dismiss.call(()),
                        {t!("close")}
                    }
                }
            },
        }
        if confirming_delete() {
            if let Some(provider) = provider {
                DeleteConfirmation {
                    provider,
                    on_cancel: move |_| confirming_delete.set(false),
                    on_confirm: delete,
                }
            }
        }
    }
}
