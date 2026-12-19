use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::AppContext,
    components::{Notification, ViewHeading},
    features::contracts::{
        components::{CategoryLabel, MonthlyFixedCostsCard},
        models::{categories, format_amount, monthly_cents, Contract, Status},
        store::ContractStore,
    },
};

use super::cost_forecast_chart::CostForecastChart;

#[component]
pub(crate) fn AnalyticsView() -> Element {
    let currency = use_context::<AppContext>().currency().as_str();
    let store = use_context::<ContractStore>();
    let today = store.today();
    let contracts = store.list();
    if contracts.is_empty()
        || contracts
            .iter()
            .all(|contract| contract.billing_schedules.billing_schedules.is_empty())
    {
        return rsx! {
            div { class: "AnalyticsView",
                ViewHeading { title: t!("analytics-title") }
                Notification {
                    headline: t!("costs-empty"),
                    description: t!("costs-empty-description"),
                }
            }
        };
    }
    let active: Vec<&Contract> = contracts
        .iter()
        .filter(|contract| contract.basics.status == Status::Active)
        .collect();
    let total_monthly: u128 = active
        .iter()
        .map(|contract| monthly_cents(contract, today, currency))
        .sum();
    let has_other_currencies = active.iter().any(|contract| {
        contract
            .current_billing_term(today)
            .is_some_and(|term| term.currency != currency)
    });
    let categories = categories();

    rsx! {
        div { class: "AnalyticsView",
            ViewHeading {
                title: t!("analytics-title"),
                subtitle: t!("analytics-subtitle"),
            }
            MonthlyFixedCostsCard {
                currency: currency.to_string(),
                monthly_total: total_monthly,
                active_count: active.len(),
                has_other_currencies,
                show_annual_total: true,
            }
            section { class: "AnalyticsView__section",
                div { class: "AnalyticsView__sectionHeading",
                    div {
                        h2 { {t!("spending-by-category")} }
                        p { {t!("active-monthly")} }
                    }
                }
                div { class: "AnalyticsView__panel AnalyticsView__categoryPanel",
                    for category in categories.iter() {
                        {
                            let category_total: u128 = active
                                .iter()
                                .filter(|contract| contract.basics.category.id == category.id)
                                .map(|contract| monthly_cents(contract, today, currency))
                                .sum();
                            let percent = if total_monthly == 0 {
                                0
                            } else {
                                (category_total * 100 / total_monthly) as u8
                            };
                            rsx! {
                                div { class: "AnalyticsView__categoryBreakdown",
                                    div { class: "AnalyticsView__breakdownHeading",
                                        CategoryLabel { category: category.clone() }
                                        strong { "{format_amount(category_total, currency)}" }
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
