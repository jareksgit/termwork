use dioxus::prelude::*;

use crate::{
    app::Route,
    components::{ButtonLink, ButtonVariant, DialogState, ViewHeading},
};

use super::{CreateContract, CreateContractDraft, CreateContractStep};

#[component]
pub(crate) fn CreateContractView(modal_step: Option<Signal<CreateContractStep>>) -> Element {
    let is_modal = modal_step.is_some();
    let page_step = use_signal(CreateContractStep::default);
    let step = modal_step.unwrap_or(page_step);
    let mut dialog_state = use_context::<Signal<DialogState>>();
    let draft = use_context::<Signal<CreateContractDraft>>();
    let mut created = use_signal(|| false);

    rsx! {
        div { class: "CreateContractView",
            if !is_modal {
                ViewHeading {
                    title: "Vertrag hinzufügen".to_string(),
                    subtitle: "Zum Speichern reichen Anbieter und Kategorie.".to_string(),
                }
            }
            if created() {
                div { class: "CreateContractView__success",
                    span { class: "CreateContractView__successIcon", aria_hidden: "true", "✓" }
                    strong { "Vertrag gespeichert" }
                    span { "Der Vertrag wurde deiner Übersicht hinzugefügt." }
                    ButtonLink {
                        to: Route::Contracts {},
                        variant: ButtonVariant::Primary,
                        "Zur Vertragsübersicht"
                    }
                }
            } else {
                CreateContract {
                    draft,
                    step,
                    is_modal,
                    on_saved: move |_| {
                        if is_modal {
                            dialog_state.set(DialogState::Closing);
                        } else {
                            created.set(true);
                        }
                    },
                }
            }
        }
    }
}
