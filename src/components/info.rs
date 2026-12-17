use dioxus::prelude::*;

#[component]
pub(crate) fn Info(
    #[props(into)] headline: String,
    #[props(into)] description: String,
    icon: Option<Element>,
) -> Element {
    rsx! {
        div { class: "Info", role: "status",
            div { class: "Info__body",
                if let Some(icon) = icon {
                    span { class: "Info__icon", aria_hidden: "true", {icon} }
                }
                div { class: "Info__content",
                    strong { class: "Info__headline",
                        span { class: "Info__line", "{headline}" }
                    }
                    p { class: "Info__description",
                        span { class: "Info__line", "{description}" }
                    }
                }
            }
        }
    }
}
