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
    #[props(default)] required: bool,
    on_value_change: EventHandler<String>,
) -> Element {
    let mount_layout = format!(
        "const control = document.getElementById({id:?});\n{}",
        include_str!("segment_control_layout.js")
    );

    rsx! {
        fieldset {
            id: "{id}",
            class: "SegmentControl",
            onmounted: move |_| { document::eval(&mount_layout); },
            legend { class: "SegmentControl__legend", "{label}" }
            div { class: "SegmentControl__segments",
                for option in options {
                    label { key: "{option.value}", class: "SegmentControl__segment",
                        Radio {
                            name: "{id}",
                            value: "{option.value}",
                            checked: option.value == value,
                            required,
                            on_value_change,
                        }
                        span { class: "SegmentControl__label", {option.label} }
                    }
                }
            }
        }
    }
}
