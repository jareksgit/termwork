use dioxus::prelude::*;

use crate::{
    app::Route,
    components::{Badge, Button, ButtonVariant, Dialog, ViewHeading},
    domain::Contract,
};

use super::details::ContractDetails;

const TITLE_ID: &str = "contract-details-title";

#[component]
pub(crate) fn ContractDetailView(id: String) -> Element {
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
                if let Some(contract) = contract.as_ref() {
                    ViewHeading {
                        title_id: TITLE_ID,
                        title: contract.provider_name.as_str(),
                        leading: rsx! {
                            Badge { label: contract.category.name.as_str(), icon: contract.category.icon.as_str() }
                        },
                    }
                } else {
                    ViewHeading { title_id: TITLE_ID, title: "Vertrag nicht gefunden" }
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
