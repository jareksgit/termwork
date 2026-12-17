use dioxus::prelude::*;

use crate::{
    components::ViewHeading,
    domain::{categories, format_euro, Contract, Status},
    features::contracts::{monthly_euro_cents, store::ContractStore},
};

use super::{cost_forecast_chart::CostForecastChart, MonthlyFixedCostsCard};

#[component]
pub(crate) fn AnalyticsView() -> Element {
    let store = use_context::<ContractStore>();
    let today = store.today();
    let contracts = store.list();
    let active: Vec<&Contract> = contracts
        .iter()
        .filter(|contract| contract.basics.status == Status::Active)
        .collect();
    let total_monthly: u64 = active
        .iter()
        .map(|contract| monthly_euro_cents(contract, today))
        .sum();
    let has_other_currencies = active.iter().any(|contract| {
        contract
            .current_billing_term(today)
            .is_some_and(|term| term.currency != "EUR")
    });
    let categories = categories();

    rsx! {
        div { class: "AnalyticsView",
            ViewHeading {
                title: "Deine Auswertung".to_string(),
                subtitle: "Kosten verstehen. Besser planen.".to_string(),
            }
            MonthlyFixedCostsCard {
                monthly_total: total_monthly,
                active_count: active.len(),
                has_other_currencies,
                show_annual_total: true,
            }
            section { class: "AnalyticsView__section",
                div { class: "AnalyticsView__sectionHeading",
                    div {
                        h2 { "Ausgaben nach Kategorie" }
                        p { "Aktive Verträge, monatlich umgerechnet" }
                    }
                }
                div { class: "AnalyticsView__panel AnalyticsView__categoryPanel",
                    for category in categories.iter() {
                        {
                            let category_total: u64 = active
                                .iter()
                                .filter(|contract| contract.basics.category.id == category.id)
                                .map(|contract| monthly_euro_cents(contract, today))
                                .sum();
                            let percent = if total_monthly == 0 {
                                0
                            } else {
                                (category_total * 100 / total_monthly) as u8
                            };
                            rsx! {
                                div { class: "AnalyticsView__categoryBreakdown",
                                    div { class: "AnalyticsView__breakdownHeading",
                                        span { "{category.icon} {category.name}" }
                                        strong { "{format_euro(category_total)}" }
                                    }
                                    div { class: "AnalyticsView__progressTrack",
                                        div {
                                            class: "AnalyticsView__progressFill",
                                            style: "width: {percent}%; background: {category.color};",
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            CostForecastChart { contracts, today }
        }
    }
}
