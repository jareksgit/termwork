use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    components::{Button, ButtonVariant},
    features::contracts::{components::CategoryLabel, models::categories},
};

#[component]
pub(super) fn ContractCategoryTabs(
    selected_category: String,
    on_category_change: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "ContractCategoryTabs ContractFilterTabs", role: "group", aria_label: t!("category"),
            Button {
                variant: ButtonVariant::Filter,
                aria_pressed: selected_category == "all",
                onclick: move |_| on_category_change.call("all".to_string()),
                {t!("all")}
            }
            for category in categories() {
                {
                    let category_id = category.id.clone();
                    rsx! {
                        Button {
                            key: "{category.id}",
                            variant: ButtonVariant::Filter,
                            aria_pressed: selected_category == category.id,
                            onclick: move |_| on_category_change.call(category_id.clone()),
                            CategoryLabel { category }
                        }
                    }
                }
            }
        }
    }
}
