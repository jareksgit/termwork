use dioxus::prelude::*;

#[component]
pub(super) fn FormRow(children: Element) -> Element {
    rsx! { div { class: "FormRow", {children} } }
}
