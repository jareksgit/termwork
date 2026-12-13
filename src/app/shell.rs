use dioxus::prelude::*;

use super::{header::AppHeader, nav::AppNav, Route};
use crate::{
    components::{Dialog, DialogState, Toast, ViewHeading},
    features::contracts::create::{
        CreateContractDraft, CreateContractFooter, CreateContractStep, CreateContractView,
    },
};

const NEW_CONTRACT_TITLE_ID: &str = "new-contract-dialog-title";

#[component]
pub fn AppShell() -> Element {
    let mut new_contract_modal_state = use_signal(DialogState::default);
    let mut new_contract_draft = use_signal(CreateContractDraft::default);
    let mut new_contract_step = use_signal(CreateContractStep::default);
    let mut is_draft_toast_visible = use_signal(|| false);
    use_context_provider(|| new_contract_modal_state);
    use_context_provider(|| new_contract_draft);
    use_context_provider(|| is_draft_toast_visible);

    rsx! {
        div { class: "AppShell",
            div { class: "AppShell__frame",
                AppHeader {}
                main { class: "AppShell__main", Outlet::<Route> {} }
                AppNav {}
                if new_contract_modal_state() != DialogState::Closed {
                    Dialog {
                        title_id: NEW_CONTRACT_TITLE_ID,
                        header: rsx! {
                            ViewHeading {
                                title_id: NEW_CONTRACT_TITLE_ID,
                                title: "Vertrag hinzufügen",
                                subtitle: "Zum Speichern reichen Anbieter und Kategorie.",
                            }
                        },
                        content: rsx! {                         CreateContractView { modal_step: new_contract_step } },
                        is_closing: new_contract_modal_state() == DialogState::Closing,
                        on_dismiss: move |_| {
                            new_contract_modal_state.set(DialogState::Closing);
                        },
                        on_close_animation_end: move |_| {
                            if new_contract_modal_state() == DialogState::Closing {
                                if new_contract_draft.read().is_dirty() {
                                    is_draft_toast_visible.set(true);
                                }
                                new_contract_step.set(CreateContractStep::default());
                                new_contract_modal_state.set(DialogState::Closed);
                            }
                        },
                        footer: rsx! {
                            CreateContractFooter {
                                step: new_contract_step,
                                on_cancel: move |_| new_contract_modal_state.set(DialogState::Closing),
                            }
                        },
                    }
                }
                if is_draft_toast_visible() {
                    Toast {
                        message: "Entwurf gespeichert".to_string(),
                        on_dismiss: move |_| is_draft_toast_visible.set(false),
                        action_label: Some("Verwerfen".to_string()),
                        on_action: move |_| {
                            new_contract_draft.set(CreateContractDraft::default());
                            is_draft_toast_visible.set(false);
                        },
                    }
                }
            }
        }
    }
}
