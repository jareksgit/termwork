use dioxus::prelude::*;

use crate::{
    components::{Info, ViewHeading},
    domain::{categories, format_euro, Contract, Status},
    features::contracts::store::ContractStore,
    features::contracts::{format_amount, monthly_euro_cents},
};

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
            section { class: "AnalyticsView__total",
                span { class: "AnalyticsView__eyebrow", "MONATLICHE GESAMTKOSTEN" }
                strong { "{format_euro(total_monthly)}" }
                span { "entspricht {format_euro(total_monthly * 12)} pro Jahr" }
                if has_other_currencies {
                    span { "Nur Preise in EUR" }
                }
            }
            section { class: "AnalyticsView__section",
                div { class: "AnalyticsView__sectionHeading",
                    div {
                        h2 { "Ausgaben nach Kategorie" }
                        p { "Aktive Verträge, monatlich umgerechnet" }
                    }
                }
                div { class: "AnalyticsView__panel",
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
            section { class: "AnalyticsView__section",
                div { class: "AnalyticsView__sectionHeading",
                    div {
                        h2 { "Aktive Verträge" }
                        p { "Übersicht über deine laufenden Verpflichtungen" }
                    }
                }
                if active.is_empty() {
                    Info {
                        headline: "Keine aktiven Verträge",
                        description: "Sobald du aktive Verträge erfasst hast, siehst du hier ihre monatlichen Kosten.",
                    }
                } else {
                    div { class: "AnalyticsView__panel",
                        for contract in active {
                            div { class: "AnalyticsView__summaryRow",
                                span { "{contract.basics.category.icon} {contract.basics.provider_name}" }
                                strong {
                                    if let Some(schedule) = contract.current_billing_term(today) {
                                        "{format_amount(contract.monthly_cost_cents(today), &schedule.currency)} / Monat"
                                    } else {
                                        "Preis offen"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
