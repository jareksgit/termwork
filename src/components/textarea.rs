use dioxus::prelude::*;

#[component]
pub(crate) fn Textarea(
    #[props(extends = textarea, extends = GlobalAttributes)] attributes: Vec<Attribute>,
    on_value_change: EventHandler<String>,
) -> Element {
    rsx! {
        textarea {
            class: "Textarea",
            oninput: move |event| on_value_change.call(event.value()),
            ..attributes,
        }
    }
}
