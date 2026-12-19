use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    components::{Button, ButtonVariant},
    features::contracts::models::Status,
};

#[component]
pub(super) fn ContractStatusTabs(
    #[props(!optional)] selected_status: Option<Status>,
    on_status_change: EventHandler<Option<Status>>,
) -> Element {
    rsx! {
        div { class: "ContractStatusTabs ContractFilterTabs", role: "group", aria_label: t!("status"),
            Button {
                variant: ButtonVariant::Filter,
                aria_pressed: selected_status.is_none(),
                onclick: move |_| on_status_change.call(None),
                {t!("all-statuses")}
            }
            for status in Status::ALL {
                Button {
                    key: "{status.value()}",
                    variant: ButtonVariant::Filter,
                    aria_pressed: selected_status == Some(status),
                    onclick: move |_| on_status_change.call(Some(status)),
                    {status.label()}
                }
            }
        }
    }
}
