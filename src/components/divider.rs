use dioxus::prelude::*;

#[component]
pub(crate) fn Divider() -> Element {
    rsx! { hr { class: "Divider" } }
}
