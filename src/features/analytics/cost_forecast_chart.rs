use chrono::{Datelike, NaiveDate};
use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::AppContext,
    components::{Select, SelectOption},
    features::contracts::models::{display_decimal_amount, format_amount, Contract},
};

use super::cost_forecast::calculate_cost_forecast;

const MONTH_NAMES: [&str; 12] = [
    "month-jan",
    "month-feb",
    "month-mar",
    "month-apr",
    "month-may",
    "month-jun",
    "month-jul",
    "month-aug",
    "month-sep",
    "month-oct",
    "month-nov",
    "month-dec",
];

#[component]
pub(super) fn CostForecastChart(contracts: Vec<Contract>, today: NaiveDate) -> Element {
    let preferred_currency = use_context::<AppContext>().currency().as_str();
    let mut forecast = calculate_cost_forecast(&contracts, today);
    forecast
        .totals
        .entry(preferred_currency.to_string())
        .or_default();
    let mut selected_currency = use_signal(|| preferred_currency.to_string());
    let (currency, amounts) = forecast
        .totals
        .get_key_value(&selected_currency())
        .or_else(|| forecast.totals.first_key_value())
        .expect("Forecast contains at least one currency");
    let total: u128 = amounts.iter().sum();
    let maximum = amounts.iter().copied().max().unwrap_or_default();
    let wide_amounts = display_decimal_amount(maximum).len() > 6;

    rsx! {
        section { class: "AnalyticsView__section CostForecastChart",
            div { class: "AnalyticsView__sectionHeading",
                div {
                    h2 { {t!("forecast-title")} }
                    p { {t!("forecast-per-month", currency: currency.as_str())} }
                }
            }
            div { class: "AnalyticsView__panel CostForecastChart__panel",
                div { class: "CostForecastChart__summary",
                    div {
                        span { class: "CostForecastChart__summaryLabel", {t!("forecast-total")} }
                        strong { class: "CostForecastChart__total", "{format_amount(total, currency)}" }
                    }
                    if forecast.totals.len() > 1 {
                        Select {
                            aria_label: t!("forecast-currency"),
                            value: currency.clone(),
                            options: forecast.totals.keys().map(|currency| SelectOption::new(currency, currency)).collect(),
                            on_value_change: move |value| selected_currency.set(value),
                        }
                    }
                }
                ol {
                    class: if wide_amounts { "CostForecastChart__months CostForecastChart__months--wideAmounts" } else { "CostForecastChart__months" },
                    aria_label: t!("forecast-monthly"),
                    for (month, amount) in forecast.months.iter().zip(amounts.iter()) {
                        {
                            let label = t!(MONTH_NAMES[month.month0() as usize]);
                            let description = format!("{label} {}: {}", month.year(), format_amount(*amount, currency));
                            let proportion = if maximum == 0 { 0.0 } else { *amount as f64 / maximum as f64 };
                            rsx! {
                                li { key: "{month}", class: "CostForecastChart__month", title: "{description}",
                                    aria_label: "{description}",
                                    div { class: "CostForecastChart__column",
                                        strong { class: "CostForecastChart__amount", "{display_decimal_amount(*amount)}" }
                                        if *amount > 0 {
                                            div {
                                                class: "CostForecastChart__bar",
                                                aria_hidden: "true",
                                                style: "height: calc(var(--forecast-bar-height) * {proportion});",
                                            }
                                        }
                                    }
                                    span { class: "CostForecastChart__monthLabel", "{label}" }
                                }
                            }
                        }
                    }
                }
                if forecast.estimated_dates || forecast.missing_prices || forecast.unknown_end {
                    div { class: "CostForecastChart__notes",
                        if forecast.estimated_dates {
                            p { {t!("forecast-estimated-dates")} }
                        }
                        if forecast.missing_prices {
                            p { {t!("forecast-missing-prices")} }
                        }
                        if forecast.unknown_end {
                            p { {t!("forecast-unknown-end")} }
                        }
                    }
                }
            }
        }
    }
}
