use dioxus::prelude::*;

use crate::{
    components::{Input, Select, SelectOption},
    domain::{format_date, ContractStatus},
    features::contracts::create::CreateContractDraft,
};

#[component]
pub(crate) fn Deadlines(mut draft: Signal<CreateContractDraft>) -> Element {
    let deadline = draft.read().deadline();

    rsx! {
        div { class: "CreateContract__field",
            label { r#for: "new-contract-status", "Status" }
            Select {
                id: "new-contract-status",
                value: draft.read().status.clone(),
                options: ContractStatus::ALL.into_iter()
                    .map(|status| SelectOption::new(status.value(), status.label())).collect(),
                on_value_change: move |value| draft.write().status = value,
            }
        }
        div { class: "CreateContract__fieldRow",
            div { class: "CreateContract__field",
                label { r#for: "new-contract-start-date", "Vertragsbeginn" }
                Input {
                    id: "new-contract-start-date",
                    r#type: "date",
                    value: draft.read().start_date.clone(),
                    on_value_change: move |value| draft.write().start_date = value,
                }
            }
            div { class: "CreateContract__field",
                label { r#for: "new-contract-min-term", "Mindestlaufzeit (Mon.)" }
                Input {
                    id: "new-contract-min-term",
                    r#type: "number", min: "1", max: "60",
                    value: draft.read().minimum_term.clone(),
                    on_value_change: move |value| draft.write().minimum_term = value,
                }
            }
        }
        div { class: "CreateContract__field",
            label { r#for: "new-contract-notice-period", "Kündigungsfrist" }
            div { class: "CreateContract__fieldPair",
                Input {
                    id: "new-contract-notice-period",
                    r#type: "number", min: "0", max: "365",
                    value: draft.read().notice_period.clone(),
                    on_value_change: move |value| draft.write().notice_period = value,
                }
                Select {
                    aria_label: "Einheit der Kündigungsfrist",
                    options: vec![SelectOption::new("months", "Monate"), SelectOption::new("days", "Tage")],
                    value: draft.read().notice_unit.clone(),
                    on_value_change: move |value| draft.write().notice_unit = value,
                }
            }
        }
        div { class: "CreateContract__field",
            label { r#for: "new-contract-auto-renew", "Verlängerung (Mon.)" }
            Input {
                id: "new-contract-auto-renew",
                r#type: "number", min: "1", max: "24",
                value: draft.read().auto_renew.clone(),
                on_value_change: move |value| draft.write().auto_renew = value,
            }
        }
        if let Some(deadline) = deadline {
            div { class: "CreateContract__deadlinePreview",
                span { "Spätester Kündigungstermin" }
                strong { "{format_date(&deadline)}" }
            }
        }
    }
}
