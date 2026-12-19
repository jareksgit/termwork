use dioxus::prelude::*;

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct SelectOption {
    value: String,
    label: String,
}

impl SelectOption {
    pub(crate) fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

#[component]
pub(crate) fn Select(
    #[props(extends = select, extends = GlobalAttributes)] attributes: Vec<Attribute>,
    #[props(into)] value: String,
    options: Vec<SelectOption>,
    #[props(default)] embedded: bool,
    on_value_change: EventHandler<String>,
) -> Element {
    let control = rsx! {
        select {
            class: "Select",
            onchange: move |event| on_value_change.call(event.value()),
            ..attributes,
            for option in options {
                option {
                    key: "{option.value}",
                    value: "{option.value}",
                    selected: option.value == value,
                    "{option.label}"
                }
            }
        }
    };

    if embedded {
        control
    } else {
        rsx! { span { class: "Select__container", {control} } }
    }
}
