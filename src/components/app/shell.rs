use dioxus::prelude::*;

use super::{
    dialog::{Dialog, DialogState},
    header::AppHeader,
    toast::Toast,
    AppNav,
};
use crate::{
    components::{
        base::{Button, ButtonVariant},
        NewContractDraft,
    },
    views::NewContractPage,
    Route,
};

#[component]
pub fn AppShell() -> Element {
    let mut new_contract_modal_state = use_signal(DialogState::default);
    let mut new_contract_draft = use_signal(NewContractDraft::default);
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
                        title_id: "new-contract-dialog-title",
                        header: rsx! {
                            h1 { id: "new-contract-dialog-title", "Vertrag hinzufügen" }
                            p { "Lege die wichtigsten Vertragsdaten an." }
                        },
                        content: rsx! { NewContractPage {} },
                        is_closing: new_contract_modal_state() == DialogState::Closing,
                        on_dismiss: move |_| {
                            new_contract_modal_state.set(DialogState::Closing);
                        },
                        on_close_animation_end: move |_| {
                            if new_contract_modal_state() == DialogState::Closing {
                                if new_contract_draft().is_dirty {
                                    is_draft_toast_visible.set(true);
                                }
                                new_contract_modal_state.set(DialogState::Closed);
                            }
                        },
                        footer: rsx! {
                            div { class: "Dialog__actions",
                                Button {
                                    variant: ButtonVariant::Soft,
                                    onclick: move |_| new_contract_modal_state.set(DialogState::Closing),
                                    "Abbrechen"
                                }
                                Button {
                                    variant: ButtonVariant::Primary,
                                    submit: true,
                                    form: "new-contract-form",
                                    "Vertrag speichern"
                                }
                            }
                        },
                    }
                }
                if is_draft_toast_visible() {
                    Toast {
                        message: "Entwurf gespeichert".to_string(),
                        action_label: Some("Verwerfen".to_string()),
                        on_action: move |_| {
                            new_contract_draft.set(NewContractDraft::default());
                            is_draft_toast_visible.set(false);
                        },
                    }
                }
            }
        }
    }
}
