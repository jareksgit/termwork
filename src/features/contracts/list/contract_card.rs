use dioxus::prelude::*;

use crate::{
    app::Route,
    components::Badge,
    domain::{display_date, Contract, ContractModel, Status},
    features::contracts::store::ContractStore,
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
    let today = use_context::<ContractStore>().today();
    let current = contract.current_billing_term(today);
    let term = current.or_else(|| contract.billing_schedules.ordered().into_iter().next());
    let price_label = term.map_or_else(
        || "Preis offen".to_string(),
        |term| {
            if current.is_none() {
                format!("{} · geplant", term.billing_cycle.label())
            } else {
                term.billing_cycle.label().to_string()
            }
        },
    );
    let dates = contract
        .term_deadlines
        .calculate(today, contract.basics.status);
    let deadline = dates
        .upcoming(today)
        .map(|event| format!("{} · {}", event.kind.label(), display_date(event.date)))
        .unwrap_or_else(|| {
            if contract.basics.status == Status::Ended {
                "Vertrag beendet".to_string()
            } else if let Some(end) = dates.final_end.filter(|date| *date < today) {
                format!("Vertragsende · {}", display_date(end))
            } else if contract.basics.status == Status::Cancelled {
                "Gekündigt · Ende unbekannt".to_string()
            } else if dates.deadline.is_some_and(|date| date < today) {
                "Kündigungstermin verstrichen".to_string()
            } else if contract.term_deadlines.model == ContractModel::OpenEnded
                && dates.earliest_end.is_some()
            {
                "Flexibel kündbar".to_string()
            } else if let Some(renewal) = dates.next_renewal {
                format!("Verlängerung · {}", display_date(renewal))
            } else if contract.term_deadlines.model == ContractModel::Fixed {
                "Vertragsende unbekannt".to_string()
            } else {
                "Keine Frist bekannt".to_string()
            }
        });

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
                    span { "{price_label}" }
                }
            }
            div { class: "ContractCard__bottom",
                StatusBadge { status: contract.basics.status }
                span { class: "ContractCard__deadline", "{deadline}" }
            }
        }
    }
}
