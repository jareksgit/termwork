use dioxus::prelude::*;

use super::{icons::CalendarIcon, Select, SelectOption};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum InputLayout {
    #[default]
    Stacked,
    Inline,
}

#[component]
pub(crate) fn InputField(
    #[props(into)] id: String,
    #[props(into)] label: String,
    #[props(default)] layout: InputLayout,
    help: Option<Element>,
    children: Element,
) -> Element {
    rsx! {
        div { class: if layout == InputLayout::Inline { "InputField InputField--inline" } else { "InputField" },
            label { r#for: "{id}", "{label}" }
            div { class: "InputField__control", {children} }
            if let Some(help) = help {
                div { class: "InputField__help", {help} }
            }
        }
    }
}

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
pub(crate) fn DateInput(
    #[props(into)] id: String,
    value: String,
    #[props(into)] described_by: Option<String>,
    on_value_change: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "DateInput",
            Input { id, r#type: "date", value, aria_describedby: described_by, on_value_change }
            span { class: "DateInput__icon", aria_hidden: "true", CalendarIcon {} }
        }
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
    #[props(into)] fixed_unit: Option<String>,
    #[props(default)] layout: InputLayout,
    inputmode: Option<&'static str>,
    on_value_change: EventHandler<String>,
    on_unit_change: EventHandler<String>,
) -> Element {
    let fixed_unit_id = format!("{id}-fixed-unit");
    let described_by = fixed_unit.as_ref().map(|_| fixed_unit_id.clone());

    rsx! {
        InputField {
            id: id.clone(),
            label,
            layout,
            div { class: "MultiInput__pair",
                Input { id: "{id}", value, inputmode, aria_describedby: described_by, on_value_change }
                if let Some(fixed_unit) = fixed_unit {
                    span { id: fixed_unit_id, class: "MultiInput__fixedUnit",
                        "{fixed_unit}"
                        span { aria_hidden: "true", "/" }
                    }
                }
                Select {
                    embedded: true,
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
