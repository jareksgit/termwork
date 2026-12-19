use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::components::{icons::CloseIcon, Button, ButtonVariant};

#[component]
pub fn Toast(
    message: String,
    on_dismiss: EventHandler<()>,
    #[props(default)] action_label: Option<String>,
    #[props(default)] on_action: Option<EventHandler<()>>,
) -> Element {
    use_effect(move || {
        spawn(async move {
            let timeout = document::eval(
                "return new Promise(resolve => setTimeout(() => resolve(null), 7000));",
            );
            if timeout.join::<()>().await.is_ok() {
                on_dismiss.call(());
            }
        });
    });

    rsx! {
        div {
            class: "Toast",
            Button {
                variant: ButtonVariant::Icon,
                aria_label: t!("close"),
                onclick: move |_| on_dismiss.call(()),
                CloseIcon {}
            }
            span {
                class: "Toast__message",
                role: "status",
                aria_live: "polite",
                aria_atomic: "true",
                "{message}"
            }
            if let (Some(action_label), Some(on_action)) = (action_label, on_action) {
                Button {
                    variant: ButtonVariant::Toast,
                    onclick: move |_| on_action.call(()),
                    "{action_label}"
                }
            }
        }
    }
}
