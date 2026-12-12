use dioxus::prelude::*;

use crate::{
    components::PageHeading,
    domain::{categories, category_for, format_euro, Contract, ContractStatus},
};

#[component]
pub fn AnalyticsPage() -> Element {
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
        div { class: "AnalyticsPage",
            PageHeading {
                title: "Deine Auswertung".to_string(),
                subtitle: "Kosten verstehen. Besser planen.".to_string()
            }
            section { class: "AnalyticsPage__total",
            span { class: "AnalyticsPage__eyebrow", "MONATLICHE GESAMTKOSTEN" }
            strong { "{format_euro(total_monthly)}" }
            span { "entspricht {format_euro(total_monthly * 12)} pro Jahr" }
        }
        section { class: "AnalyticsPage__section",
            div { class: "AnalyticsPage__sectionHeading",
                div {
                    h2 { "Ausgaben nach Kategorie" }
                    p { "Aktive Verträge, monatlich umgerechnet" }
                }
            }
            div { class: "AnalyticsPage__panel",
                for category in categories.iter() {
                    {
                        let category_total: u64 = active
                            .iter()
                            .filter(|contract| contract.category_id == category.id)
                            .map(|contract| contract.monthly_cost_cents())
                            .sum();
                        let percent = if total_monthly == 0 { 0 } else { (category_total * 100 / total_monthly) as u8 };
                        rsx! {
                            div { class: "AnalyticsPage__categoryBreakdown",
                                div { class: "AnalyticsPage__breakdownHeading",
                                    span { "{category.icon} {category.name}" }
                                    strong { "{format_euro(category_total)}" }
                                }
                                div { class: "AnalyticsPage__progressTrack",
                                    div { class: "AnalyticsPage__progressFill", style: "width: {percent}%; background: {category.color};" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        section { class: "AnalyticsPage__section",
            div { class: "AnalyticsPage__sectionHeading",
                div {
                    h2 { "Aktive Verträge" }
                    p { "Übersicht über deine laufenden Verpflichtungen" }
                }
            }
            div { class: "AnalyticsPage__panel",
                for contract in active {
                    div { class: "AnalyticsPage__summaryRow",
                        span { "{category_for(&contract.category_id).icon} {contract.provider_name}" }
                        strong { "{format_euro(contract.monthly_cost_cents())} / Monat" }
                    }
                }
            }
        }
    }
}
