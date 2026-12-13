use dioxus::prelude::*;

use super::Radio;

#[derive(Clone, PartialEq)]
pub(crate) struct SegmentOption {
    pub(crate) value: String,
    pub(crate) label: Element,
}

#[component]
pub(crate) fn SegmentControl(
    #[props(into)] id: String,
    #[props(into)] label: String,
    #[props(into)] value: String,
    options: Vec<SegmentOption>,
    on_value_change: EventHandler<String>,
) -> Element {
    rsx! {
        fieldset { id: "{id}", class: "SegmentControl",
            legend { class: "SegmentControl__legend", "{label}" }
            div { class: "SegmentControl__segments",
                for option in options {
                    label { key: "{option.value}", class: "SegmentControl__segment",
                        Radio {
                            name: "{id}",
                            value: "{option.value}",
                            checked: option.value == value,
                            on_value_change,
                        }
                        {option.label}
                    }
                }
            }
        }
    }
}
