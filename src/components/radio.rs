use dioxus::prelude::*;

#[component]
pub(crate) fn Radio(
    #[props(into)] name: String,
    #[props(into)] value: String,
    checked: bool,
    #[props(default)] required: bool,
    on_value_change: EventHandler<String>,
) -> Element {
    rsx! {
        input {
            class: "Radio",
            r#type: "radio",
            name,
            value,
            checked,
            required,
            onchange: move |event| on_value_change.call(event.value()),
        }
    }
}
