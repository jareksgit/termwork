use dioxus::prelude::*;

use crate::{
    components::ViewHeading,
    domain::{Contract, Status},
    features::{
        analytics::MonthlyFixedCostsCard,
        contracts::{monthly_euro_cents, store::ContractStore},
    },
};

use super::{
    annual_budget_card::AnnualBudgetCard, next_deadline_card::NextDeadlineCard,
    upcoming_deadlines::UpcomingDeadlines,
};

#[component]
pub(crate) fn DashboardView() -> Element {
    let store = use_context::<ContractStore>();
    let today = store.today();
    let contracts = store.list();
    let active: Vec<&Contract> = contracts
        .iter()
        .filter(|contract| contract.basics.status == Status::Active)
        .collect();
    let active_count = active.len();
    let monthly_total: u64 = active
        .iter()
        .map(|contract| monthly_euro_cents(contract, today))
        .sum();
    let has_other_currencies = active.iter().any(|contract| {
        contract
            .current_billing_term(today)
            .is_some_and(|term| term.currency != "EUR")
    });
    let next_deadline = contracts
        .into_iter()
        .filter_map(|contract| {
            contract
                .term_deadlines
                .calculate(today, contract.basics.status)
                .upcoming(today)
                .map(|event| (contract, event))
        })
        .min_by_key(|(_, event)| event.date);

    rsx! {
        div { class: "DashboardView",
            ViewHeading {
                title: "Deine Verträge".to_string(),
                subtitle: "Alles Wichtige. Klar sortiert.".to_string(),
            }
            MonthlyFixedCostsCard {
                monthly_total,
                active_count,
                has_other_currencies,
                show_annual_total: true,
            }
            section { class: "DashboardView__metrics",
                NextDeadlineCard { deadline: next_deadline.clone() }
                AnnualBudgetCard { monthly_total }
            }
            UpcomingDeadlines { deadline: next_deadline }
        }
    }
}
