use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::components::{Button, ButtonVariant};

use super::ContractSort;

#[component]
pub(super) fn ContractSortTabs(
    sort_order: ContractSort,
    on_sort_change: EventHandler<ContractSort>,
) -> Element {
    rsx! {
        div { class: "ContractSortTabs ContractFilterTabs", role: "group", aria_label: t!("contract-sort"),
            for sort in ContractSort::ALL {
                Button {
                    variant: ButtonVariant::Filter,
                    aria_pressed: sort_order == sort,
                    onclick: move |_| on_sort_change.call(sort),
                    {sort.label()}
                }
            }
        }
    }
}
