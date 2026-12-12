use dioxus::prelude::*;

use crate::{
    domain::{category_for, format_date, format_euro, Contract, ContractStatus},
    Route,
};

use super::base::{Badge, BadgeVariant};

#[component]
fn ContractStatusBadge(status: ContractStatus) -> Element {
    let variant = match status {
        ContractStatus::Pending => BadgeVariant::Warning,
        ContractStatus::Active => BadgeVariant::Success,
        ContractStatus::NoticeSent => BadgeVariant::Info,
        ContractStatus::Cancelled | ContractStatus::Ended => BadgeVariant::Neutral,
    };

    rsx! { Badge { variant, label: status.label(), icon: "●" } }
}

#[component]
pub fn ContractCard(contract: Contract) -> Element {
    let category = category_for(&contract.category_id);
    let term = contract.current_billing_term();
    let deadline = contract
        .cancellation_rule
        .cancellation_deadline_cached
        .as_deref()
        .map(format_date)
        .unwrap_or_else(|| "Keine Frist hinterlegt".to_string());

    rsx! {
        Link { to: Route::ContractDetail { id: contract.id.clone() }, class: "ContractCard",
            div { class: "ContractCard__top",
                div { class: "ContractCard__provider",
                    h3 { "{contract.provider_name}" }
                    Badge { label: category.name, icon: category.icon }
                }
                div { class: "ContractCard__price",
                    strong { "{term.map(|item| format_euro(item.amount_cents)).unwrap_or_else(|| \"—\".to_string())}" }
                    span { "{term.map(|item| item.billing_cycle.label()).unwrap_or(\"Preis offen\")}" }
                }
            }
            div { class: "ContractCard__bottom",
                ContractStatusBadge { status: contract.status }
                span { class: "ContractCard__deadline", "Frist · {deadline}" }
            }
        }
    }
}
