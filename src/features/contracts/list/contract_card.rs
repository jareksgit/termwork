use dioxus::prelude::*;

use crate::{
    app::Route,
    components::Badge,
    domain::{format_date, Contract, Status},
};

use super::super::components::{format_billing_amount, status_badge_variant};

#[component]
fn StatusBadge(status: Status) -> Element {
    rsx! {
        Badge { variant: status_badge_variant(status), label: status.label(), icon: "●" }
    }
}

#[component]
pub fn ContractCard(contract: Contract) -> Element {
    let term = contract.current_billing_term();
    let deadline = contract
        .term_deadlines
        .cancellation_deadline
        .as_deref()
        .map(format_date)
        .unwrap_or_else(|| "Keine Frist hinterlegt".to_string());

    rsx! {
        Link {
            to: Route::ContractDetail {
                id: contract.id.clone(),
            },
            class: "ContractCard",
            div { class: "ContractCard__top",
                div { class: "ContractCard__provider",
                    h3 { "{contract.basics.provider_name}" }
                    Badge {
                        label: contract.basics.category.name.as_str(),
                        icon: contract.basics.category.icon.as_str(),
                    }
                }
                div { class: "ContractCard__price",
                    strong { "{term.map(format_billing_amount).unwrap_or_else(|| \"—\".to_string())}" }
                    span { "{term.map(|item| item.billing_cycle.label()).unwrap_or(\"Preis offen\")}" }
                }
            }
            div { class: "ContractCard__bottom",
                StatusBadge { status: contract.basics.status }
                span { class: "ContractCard__deadline", "Frist · {deadline}" }
            }
        }
    }
}
