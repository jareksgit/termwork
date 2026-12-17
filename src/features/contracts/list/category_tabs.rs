use dioxus::prelude::*;

use crate::{
    components::{Button, ButtonVariant},
    domain::categories,
};

#[component]
pub(super) fn ContractCategoryTabs(
    selected_category: String,
    on_category_change: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "ContractCategoryTabs",
            Button {
                variant: ButtonVariant::Filter,
                aria_pressed: selected_category == "all",
                onclick: move |_| on_category_change.call("all".to_string()),
                "Alle"
            }
            for category in categories() {
                Button {
                    key: "{category.id}",
                    variant: ButtonVariant::Filter,
                    aria_pressed: selected_category == category.id,
                    onclick: move |_| on_category_change.call(category.id.clone()),
                    "{category.icon} {category.name}"
                }
            }
        }
    }
}
