use dioxus::prelude::*;

use crate::{
    components::{Button, ButtonVariant, Input, ViewHeading},
    domain::{categories, Contract},
    features::contracts::store::ContractStore,
};

use super::ContractCard;

#[component]
pub(crate) fn ContractsListView() -> Element {
    let all_contracts = use_context::<ContractStore>().list();
    let mut query = use_signal(String::new);
    let mut selected_category = use_signal(|| "all".to_string());
    let categories = categories();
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
                title: "Verträge".to_string(),
                subtitle: "{filtered.len()} von {all_contracts.len()} Verträgen",
            }
            label { class: "ContractsListView__search",
                span { aria_hidden: "true", "⌕" }
                Input {
                    r#type: "search",
                    aria_label: "Anbieter oder Vertragsnummer suchen",
                    placeholder: "Anbieter oder Vertragsnummer suchen",
                    value: query(),
                    on_value_change: move |value| query.set(value),
                }
            }
            div { class: "ContractsListView__categoryFilters",
                Button {
                    variant: ButtonVariant::Filter,
                    aria_pressed: selected_category() == "all",
                    onclick: move |_| selected_category.set("all".to_string()),
                    "Alle"
                }
                for category in categories.iter() {
                    Button {
                        variant: ButtonVariant::Filter,
                        aria_pressed: selected_category() == category.id,
                        onclick: {
                            let id = category.id.clone();
                            move |_| selected_category.set(id.clone())
                        },
                        "{category.icon} {category.name}"
                    }
                }
            }
            if filtered.is_empty() {
                div { class: "ContractsListView__empty",
                    span { class: "ContractsListView__emptyIcon", "⌕" }
                    strong { "Keine Verträge gefunden" }
                    span { "Passe deine Suche oder Kategorie an." }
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
