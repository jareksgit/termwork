use dioxus::prelude::*;

#[component]
pub(crate) fn Input(
    #[props(extends = input, extends = GlobalAttributes)] attributes: Vec<Attribute>,
    on_value_change: EventHandler<String>,
) -> Element {
    rsx! {
        input { class: "Input", oninput: move |event| on_value_change.call(event.value()), ..attributes }
    }
}
