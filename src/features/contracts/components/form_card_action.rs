use dioxus::prelude::*;

#[component]
pub(super) fn FormCardAction(
    label: String,
    icon: Element,
    #[props(default)] danger: bool,
    aria_expanded: Option<bool>,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button {
            class: if danger {
                "Button Button--icon-text Button--icon-text-danger CreateContract__cardActions"
            } else {
                "Button Button--icon-text CreateContract__cardActions"
            },
            r#type: "button",
            aria_expanded: aria_expanded.map(|expanded| expanded.to_string()),
            onclick,
            span { class: "Button__leadingIcon", aria_hidden: "true", {icon} }
            "{label}"
        }
    }
}
