use dioxus::prelude::*;

use crate::{
    components::ViewHeading,
    domain::{categories, format_euro, Contract, ContractStatus},
};

#[component]
pub(crate) fn AnalyticsView() -> Element {
    let contracts = use_context::<Signal<Vec<Contract>>>()();
    let active: Vec<&Contract> = contracts
        .iter()
        .filter(|contract| contract.status == ContractStatus::Active)
        .collect();
    let total_monthly: u64 = active
        .iter()
        .map(|contract| contract.monthly_cost_cents())
        .sum();
    let categories = categories();

    rsx! {
        div { class: "AnalyticsView",
            ViewHeading {
                title: "Deine Auswertung".to_string(),
                subtitle: "Kosten verstehen. Besser planen.".to_string()
            }
            section { class: "AnalyticsView__total",
            span { class: "AnalyticsView__eyebrow", "MONATLICHE GESAMTKOSTEN" }
            strong { "{format_euro(total_monthly)}" }
            span { "entspricht {format_euro(total_monthly * 12)} pro Jahr" }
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
                            .filter(|contract| contract.category.id == category.id)
                            .map(|contract| contract.monthly_cost_cents())
                            .sum();
                        let percent = if total_monthly == 0 { 0 } else { (category_total * 100 / total_monthly) as u8 };
                        rsx! {
                            div { class: "AnalyticsView__categoryBreakdown",
                                div { class: "AnalyticsView__breakdownHeading",
                                    span { "{category.icon} {category.name}" }
                                    strong { "{format_euro(category_total)}" }
                                }
                                div { class: "AnalyticsView__progressTrack",
                                    div { class: "AnalyticsView__progressFill", style: "width: {percent}%; background: {category.color};" }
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
            div { class: "AnalyticsView__panel",
                for contract in active {
                    div { class: "AnalyticsView__summaryRow",
                        span { "{contract.category.icon} {contract.provider_name}" }
                        strong {
                            if contract.billing_terms.is_empty() {
                                "Preis offen"
                            } else {
                                "{format_euro(contract.monthly_cost_cents())} / Monat"
                            }
                        }
                    }
                }
            }
        }
    }
}
