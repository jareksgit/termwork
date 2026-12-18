use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    components::{Input, Notification, ViewHeading},
    features::contracts::{models::Contract, store::ContractStore},
};

use super::{category_tabs::ContractCategoryTabs, ContractCard};

#[component]
pub(crate) fn ContractsListView() -> Element {
    let all_contracts = use_context::<ContractStore>().list();
    let mut query = use_signal(String::new);
    let mut selected_category = use_signal(|| "all".to_string());
    let filtered: Vec<Contract> = all_contracts
        .iter()
        .filter(|contract| {
            let matches_category =
                selected_category() == "all" || contract.basics.category.id == selected_category();
            let matches_query = query().trim().is_empty()
                || contract
                    .basics
                    .provider_name
                    .to_lowercase()
                    .contains(&query().to_lowercase())
                || contract
                    .details
                    .contract_number
                    .as_deref()
                    .unwrap_or_default()
                    .to_lowercase()
                    .contains(&query().to_lowercase());
            matches_category && matches_query
        })
        .cloned()
        .collect();

    rsx! {
        div { class: "ContractsListView",
            ViewHeading {
                title: t!("contracts"),
                subtitle: t!("contract-count", filtered: filtered.len(), total: all_contracts.len()),
            }
            label { class: "ContractsListView__search",
                span { aria_hidden: "true", "⌕" }
                Input {
                    r#type: "search",
                    aria_label: t!("search-contracts"),
                    placeholder: t!("search-contracts"),
                    value: query(),
                    on_value_change: move |value| query.set(value),
                }
            }
            ContractCategoryTabs {
                selected_category: selected_category(),
                on_category_change: move |category| selected_category.set(category),
            }
            if filtered.is_empty() {
                Notification {
                    icon: rsx! { "⌕" },
                    headline: t!("no-contracts"),
                    description: t!("search-adjust"),
                }
            } else {
                div { class: "ContractsListView__contractList",
                    for contract in filtered {
                        ContractCard { contract }
                    }
                }
            }
        }
    }
}
