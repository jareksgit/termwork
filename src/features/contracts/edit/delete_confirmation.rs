use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::components::{Button, ButtonVariant, Dialog, ViewHeading};

const TITLE_ID: &str = "contract-delete-title";
const DESCRIPTION_ID: &str = "contract-delete-description";

#[component]
pub(super) fn DeleteConfirmation(
    provider: String,
    on_cancel: EventHandler<()>,
    on_confirm: EventHandler<()>,
) -> Element {
    let mut closing = use_signal(|| false);
    let dismiss = use_callback(move |()| closing.set(true));

    rsx! {
        Dialog {
            title_id: TITLE_ID,
            description_id: DESCRIPTION_ID,
            is_closing: closing(),
            on_dismiss: dismiss,
            on_close_animation_end: on_cancel,
            header: rsx! {
                ViewHeading { title_id: TITLE_ID, title: t!("delete-contract-question") }
            },
            content: rsx! {
                p { id: DESCRIPTION_ID, class: "ContractDeleteConfirmation__text",
                    {t!("delete-contract-description", provider: provider.as_str())}
                }
                div { class: "Dialog__actions",
                    Button {
                        variant: ButtonVariant::Soft,
                        onclick: move |_| dismiss.call(()),
                        {t!("cancel")}
                    }
                    Button {
                        variant: ButtonVariant::Danger,
                        onclick: move |_| {
                            if !closing() {
                                closing.set(true);
                                on_confirm.call(());
                            }
                        },
                        {t!("delete-permanently")}
                    }
                }
            },
        }
    }
}
