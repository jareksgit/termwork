use dioxus::prelude::*;

use crate::{
    components::{
        base::{Button, ButtonVariant, Input},
        ContractCard, PageHeading,
    },
    domain::{categories, Contract},
};

#[component]
pub fn ContractsPage() -> Element {
    let all_contracts = use_context::<Signal<Vec<Contract>>>()();
    let mut query = use_signal(String::new);
    let mut selected_category = use_signal(|| "all".to_string());
    let categories = categories();
    let filtered: Vec<Contract> = all_contracts
        .iter()
        .filter(|contract| {
            let matches_category =
                selected_category() == "all" || contract.category_id == selected_category();
            let matches_query = query().trim().is_empty()
                || contract
                    .provider_name
                    .to_lowercase()
                    .contains(&query().to_lowercase())
                || contract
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
        div { class: "ContractsPage",
            PageHeading {
                title: "Verträge".to_string(),
                subtitle: "{filtered.len()} von {all_contracts.len()} Verträgen"
            }
            label { class: "ContractsPage__search",
            span { aria_hidden: "true", "⌕" }
            Input {
                r#type: "search",
                aria_label: "Anbieter oder Vertragsnummer suchen",
                placeholder: "Anbieter oder Vertragsnummer suchen",
                value: query(),
                on_value_change: move |value| query.set(value)
            }
        }
        div { class: "ContractsPage__categoryFilters",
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
        }
        if filtered.is_empty() {
            div { class: "ContractsPage__empty",
                span { class: "ContractsPage__emptyIcon", "⌕" }
                strong { "Keine Verträge gefunden" }
                span { "Passe deine Suche oder Kategorie an." }
            }
        } else {
            div { class: "ContractsPage__contractList",
                for contract in filtered {
                    ContractCard { contract }
                }
            }
        }
    }
}
