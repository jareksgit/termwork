use dioxus::prelude::*;
use dioxus_i18n::t;

#[component]
pub(crate) fn Toggle(
    label: String,
    description: String,
    value: bool,
    on_change: EventHandler<bool>,
) -> Element {
    rsx! {
        div { class: "Toggle__row",
            div { class: "Toggle__copy",
                strong { "{label}" }
                span { "{description}" }
            }
            button {
                class: if value { "Toggle__button Toggle__button--enabled" } else { "Toggle__button" },
                r#type: "button",
                aria_label: "{label}",
                aria_pressed: value,
                onclick: move |_| on_change.call(!value),
                span { class: "Toggle__track",
                    span { class: "Toggle__thumb" }
                }
                span { class: "Toggle__state", if value { {t!("on")} } else { {t!("off")} } }
            }
        }
    }
}
