use dioxus::prelude::*;

use crate::components::base::{Button, ButtonVariant};

#[component]
pub fn Toast(
    message: String,
    #[props(default)] action_label: Option<String>,
    #[props(default)] on_action: Option<EventHandler<()>>,
) -> Element {
    rsx! {
        div {
            class: "Toast",
            role: "status",
            aria_live: "polite",
            aria_atomic: "true",
            span { class: "Toast__message", "{message}" }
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
