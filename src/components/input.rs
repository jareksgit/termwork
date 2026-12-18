use dioxus::prelude::*;

use super::{Select, SelectOption};

#[component]
pub(crate) fn Input(
    #[props(extends = input, extends = GlobalAttributes)] attributes: Vec<Attribute>,
    on_value_change: EventHandler<String>,
) -> Element {
    rsx! {
        input { class: "Input", oninput: move |event| on_value_change.call(event.value()), ..attributes }
    }
}

#[component]
pub(crate) fn MultiInput(
    #[props(into)] id: String,
    #[props(into)] unit_id: String,
    #[props(into)] label: String,
    #[props(into)] unit_label: String,
    #[props(into)] value: String,
    #[props(into)] unit: String,
    unit_options: Vec<SelectOption>,
    inputmode: Option<&'static str>,
    on_value_change: EventHandler<String>,
    on_unit_change: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "MultiInput",
            label { r#for: "{id}", "{label}" }
            div { class: "MultiInput__pair",
                Input { id: "{id}", value, inputmode, on_value_change }
                Select {
                    id: unit_id,
                    aria_label: unit_label,
                    value: unit,
                    options: unit_options,
                    on_value_change: on_unit_change,
                }
            }
        }
    }
}
