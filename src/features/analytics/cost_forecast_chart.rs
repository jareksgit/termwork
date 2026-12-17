use chrono::{Datelike, NaiveDate};
use dioxus::prelude::*;

use crate::{
    components::{Select, SelectOption},
    domain::{format_decimal_amount, Contract},
    features::contracts::format_amount,
};

use super::cost_forecast::calculate_cost_forecast;

const MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez",
];

#[component]
pub(super) fn CostForecastChart(contracts: Vec<Contract>, today: NaiveDate) -> Element {
    let forecast = calculate_cost_forecast(&contracts, today);
    let mut selected_currency = use_signal(|| "EUR".to_string());
    let (currency, amounts) = forecast
        .totals
        .get_key_value(&selected_currency())
        .or_else(|| forecast.totals.first_key_value())
        .expect("Forecast contains at least one currency");
    let total: u128 = amounts.iter().sum();
    let maximum = amounts.iter().copied().max().unwrap_or_default();
    let wide_amounts = format_decimal_amount(maximum).len() > 6;

    rsx! {
        section { class: "AnalyticsView__section CostForecastChart",
            div { class: "AnalyticsView__sectionHeading",
                div {
                    h2 { "12-Monats-Kostenvorschau" }
                    p { "Kosten je Kalendermonat · {currency}" }
                }
            }
            div { class: "AnalyticsView__panel CostForecastChart__panel",
                div { class: "CostForecastChart__summary",
                    div {
                        span { class: "CostForecastChart__summaryLabel", "Voraussichtliche Gesamtkosten" }
                        strong { class: "CostForecastChart__total", "{format_amount(total, currency)}" }
                    }
                    if forecast.totals.len() > 1 {
                        Select {
                            aria_label: "Währung der Kostenvorschau",
                            value: currency.clone(),
                            options: forecast.totals.keys().map(|currency| SelectOption::new(currency, currency)).collect(),
                            on_value_change: move |value| selected_currency.set(value),
                        }
                    }
                }
                ol {
                    class: if wide_amounts { "CostForecastChart__months CostForecastChart__months--wideAmounts" } else { "CostForecastChart__months" },
                    aria_label: "Voraussichtliche Kosten nach Monat",
                    for (month, amount) in forecast.months.iter().zip(amounts.iter()) {
                        {
                            let label = MONTH_NAMES[month.month0() as usize];
                            let description = format!("{label} {}: {}", month.year(), format_amount(*amount, currency));
                            let proportion = if maximum == 0 { 0.0 } else { *amount as f64 / maximum as f64 };
                            rsx! {
                                li { key: "{month}", class: "CostForecastChart__month", title: "{description}",
                                    aria_label: "{description}",
                                    div { class: "CostForecastChart__column",
                                        strong { class: "CostForecastChart__amount", "{format_decimal_amount(*amount)}" }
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
                            p { "Fehlende Abbuchungstermine werden anhand der Preisstufen und Zahlungsintervalle geschätzt." }
                        }
                        if forecast.missing_prices {
                            p { "Für einige Verträge fehlen Preisangaben." }
                        }
                        if forecast.unknown_end {
                            p { "Für gekündigte Verträge ohne bekanntes Enddatum wird weiterhin mit Zahlungen gerechnet." }
                        }
                    }
                }
            }
        }
    }
}
