use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::{AppContext, Route},
    components::{ButtonLink, ButtonVariant, Input, Notification, ViewHeading},
    features::contracts::{
        models::{Contract, Status},
        store::ContractStore,
    },
};

use super::{
    category_tabs::ContractCategoryTabs, sort_tabs::ContractSortTabs,
    status_tabs::ContractStatusTabs, ContractCard, ContractSort,
};

#[component]
pub(crate) fn ContractsListView(
    mut query: Signal<String>,
    mut selected_category: Signal<String>,
    mut selected_status: Signal<Option<Status>>,
    mut sort_order: Signal<ContractSort>,
) -> Element {
    let store = use_context::<ContractStore>();
    let currency = use_context::<AppContext>().currency().as_str();
    let all_contracts = store.list();
    let search = query().to_lowercase();
    let category = selected_category();
    let status = selected_status();
    let mut filtered: Vec<Contract> = all_contracts
        .iter()
        .filter(|contract| {
            let matches_category = category == "all" || contract.basics.category.id == category;
            let matches_status = status.is_none_or(|status| contract.basics.status == status);
            let matches_query = search.trim().is_empty()
                || contract
                    .basics
                    .provider_name
                    .to_lowercase()
                    .contains(&search)
                || contract
                    .details
                    .contract_number
                    .as_deref()
                    .unwrap_or_default()
                    .to_lowercase()
                    .contains(&search);
            matches_category && matches_status && matches_query
        })
        .cloned()
        .collect();
    sort_order().apply(&mut filtered, store.today(), currency);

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
            div { class: "ContractsListView__filters",
                ContractCategoryTabs {
                    selected_category: category,
                    on_category_change: move |category| selected_category.set(category),
                }
                ContractStatusTabs {
                    selected_status: status,
                    on_status_change: move |status| selected_status.set(status),
                }
                ContractSortTabs {
                    sort_order: sort_order(),
                    on_sort_change: move |sort| sort_order.set(sort),
                }
            }
            if all_contracts.is_empty() {
                section { class: "EmptyActions",
                    Notification {
                        headline: t!("no-contracts-yet"),
                        description: t!("first-contract-help"),
                    }
                    ButtonLink {
                        to: Route::ContractEdit { id: None, section: None },
                        variant: ButtonVariant::Primary,
                        {t!("first-contract")}
                    }
                }
            } else if filtered.is_empty() {
                Notification {
                    icon: rsx! { "⌕" },
                    headline: if query().trim().is_empty() { t!("no-filter-results") } else { t!("no-search-results") },
                    description: t!("search-adjust"),
                }
            } else {
                div { class: "ContractsListView__contractList",
                    for contract in filtered {
                        ContractCard { key: "{contract.id}", contract }
                    }
                }
            }
        }
    }
}
