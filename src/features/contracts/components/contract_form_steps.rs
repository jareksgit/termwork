use dioxus::prelude::*;
use dioxus_i18n::t;

use super::super::edit::ContractStep;

#[component]
pub(in crate::features::contracts) fn ContractFormSteps(step: ContractStep) -> Element {
    let active_index = step as usize;
    let total = ContractStep::ALL.len();

    rsx! {
        div { class: "ContractFormSteps",
            div { class: "ContractFormSteps__heading", aria_live: "polite", aria_atomic: "true",
                h2 { "{step.label()}" }
                span { {t!("step-counter", current: active_index + 1, total: total)} }
            }
            div { class: "ContractFormSteps__track", aria_hidden: "true",
                for index in 0..total {
                    span {
                        class: if index == active_index {
                            "ContractFormSteps__segment ContractFormSteps__segment--current"
                        } else if index < active_index {
                            "ContractFormSteps__segment ContractFormSteps__segment--previous"
                        } else {
                            "ContractFormSteps__segment"
                        },
                    }
                }
            }
        }
    }
}
