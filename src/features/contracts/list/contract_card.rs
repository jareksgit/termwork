use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::{AppContext, Route},
    components::Badge,
    features::contracts::{
        models::{format_billing_amount, Contract, ContractModel, Status},
        store::ContractStore,
    },
};

use super::super::components::status_badge_variant;

#[component]
fn StatusBadge(status: Status) -> Element {
    rsx! {
        Badge { variant: status_badge_variant(status), label: status.label(), icon: "●" }
    }
}

#[component]
pub fn ContractCard(contract: Contract) -> Element {
    let date_format = use_context::<AppContext>().date_format();
    let today = use_context::<ContractStore>().today();
    let current = contract.current_billing_term(today);
    let term = current.or_else(|| contract.billing_schedules.ordered().into_iter().next());
    let price_label = term.map_or_else(
        || t!("price-unknown"),
        |term| {
            if current.is_none() {
                t!("planned-billing", cycle: term.billing_cycle.label())
            } else {
                term.billing_cycle.label()
            }
        },
    );
    let dates = contract
        .term_deadlines
        .calculate(today, contract.basics.status);
    let deadline = dates
        .upcoming(today)
        .map(|event| {
            format!(
                "{} · {}",
                event.kind.label(),
                date_format.display_date(event.date)
            )
        })
        .unwrap_or_else(|| {
            if contract.basics.status == Status::Ended {
                t!("contract-ended-short")
            } else if let Some(end) = dates.final_end.filter(|date| *date < today) {
                t!("contract-end-date", date: date_format.display_date(end))
            } else if contract.basics.status == Status::Cancelled {
                t!("cancelled-end-unknown")
            } else if dates.deadline.is_some_and(|date| date < today) {
                t!("cancel-deadline-passed")
            } else if contract.term_deadlines.model == ContractModel::OpenEnded
                && dates.earliest_end.is_some()
            {
                t!("flexible-cancellation")
            } else if let Some(renewal) = dates.next_renewal {
                t!("renewal-date", date: date_format.display_date(renewal))
            } else if contract.term_deadlines.model == ContractModel::Fixed {
                t!("contract-end-unknown")
            } else {
                t!("no-known-deadline")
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
                        label: contract.basics.category.display_name(),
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
