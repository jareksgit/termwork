use dioxus::prelude::*;

use crate::components::{Button, ButtonVariant};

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
