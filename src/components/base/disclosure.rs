use dioxus::prelude::*;

use super::{Button, ButtonVariant};

#[component]
pub(crate) fn Disclosure(
    #[props(into)] label: String,
    expanded: bool,
    on_toggle: EventHandler<bool>,
    children: Element,
) -> Element {
    rsx! {
        div { class: "Disclosure",
            Button {
                variant: ButtonVariant::Disclosure,
                aria_expanded: expanded,
                onclick: move |_| on_toggle.call(!expanded),
                span { "{label}" }
                span { aria_hidden: "true", if expanded { "−" } else { "+" } }
            }
            if expanded {
                div { class: "Disclosure__content", {children} }
            }
        }
    }
}
