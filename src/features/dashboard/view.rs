use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::{AppContext, Route},
    components::{Badge, BadgeVariant, Button, ButtonLink, ButtonVariant, ViewHeading},
    features::contracts::{
        components::CostSummaryCard,
        models::{format_amount, monthly_cents, Contract, Status, TermEvent, TermEventKind},
        store::ContractStore,
    },
};

use super::upcoming_deadlines::UpcomingDeadlines;

#[component]
pub(crate) fn DashboardView() -> Element {
    let currency = use_context::<AppContext>().currency().as_str();
    let store = use_context::<ContractStore>();
    let today = store.today();
    let contracts = store.list();
    if contracts.is_empty() {
        return rsx! {
            div { class: "DashboardView",
                ViewHeading { title: t!("welcome-title"), subtitle: t!("welcome-description") }
                section { class: "EmptyActions",
                    ButtonLink {
                        to: Route::ContractEdit { id: None, section: None },
                        variant: ButtonVariant::Primary,
                        {t!("first-contract")}
                    }
                    if !store.uses_mock_data() {
                        Button {
                            variant: ButtonVariant::Soft,
                            onclick: move |_| store.set_mock_data(true),
                            {t!("mock-data")}
                        }
                    }
                }
            }
        };
    }
    let active: Vec<&Contract> = contracts
        .iter()
        .filter(|contract| contract.basics.status == Status::Active)
        .collect();
    let active_count = active.len();
    let monthly_total: u64 = active
        .iter()
        .map(|contract| monthly_cents(contract, today, currency))
        .sum();
    let has_other_currencies = active.iter().any(|contract| {
        contract
            .current_billing_term(today)
            .is_some_and(|term| term.currency != currency)
    });
    let mut deadlines = Vec::new();
    let mut expired = Vec::new();
    for contract in contracts {
        let dates = contract
            .term_deadlines
            .calculate(today, contract.basics.status);
        if let Some(event) = dates.upcoming(today) {
            deadlines.push((contract.clone(), event));
        }
        if dates.events_enabled && dates.manual {
            if let Some(date) = dates.deadline.filter(|date| *date < today) {
                expired.push((
                    contract,
                    TermEvent {
                        date,
                        kind: TermEventKind::Cancellation,
                    },
                ));
            }
        }
    }
    deadlines.sort_by_key(|(_, event)| event.date);
    expired.sort_by_key(|(_, event)| std::cmp::Reverse(event.date));

    rsx! {
        div { class: "DashboardView",
            ViewHeading {
                title: t!("dashboard-title"),
            }
            CostSummaryCard {
                label: rsx! { {t!("fixed-costs")} },
                value: format_amount(monthly_total, currency),
                status: rsx! { Badge { variant: BadgeVariant::Success, label: rsx! { {t!("active-contract-count", count: active_count)} }, icon: "●" } },
                interval: t!("billing-monthly"),
                primary_detail: has_other_currencies.then(|| t!("monthly-only-currency", currency: currency)),
                additional: rsx! {
                    div { class: "CostSummaryCard__highlight",
                        span { {t!("annual-costs")} }
                        strong { "{format_amount(u128::from(monthly_total) * 12, currency)}" }
                    }
                },
            }
            UpcomingDeadlines { deadlines, today }
            if !expired.is_empty() {
                UpcomingDeadlines { deadlines: expired, today, expired: true }
            }
        }
    }
}
