use dioxus::prelude::*;

#[component]
pub(crate) fn Notification(
    #[props(into)] headline: String,
    #[props(into)] description: String,
    icon: Option<Element>,
) -> Element {
    rsx! {
        div { class: "Notification", role: "status",
            div { class: "Notification__body",
                if let Some(icon) = icon {
                    span { class: "Notification__icon", aria_hidden: "true", {icon} }
                }
                div { class: "Notification__content",
                    strong { class: "Notification__headline",
                        span { class: "Notification__line", "{headline}" }
                    }
                    p { class: "Notification__description",
                        span { class: "Notification__line", "{description}" }
                    }
                }
            }
        }
    }
}
