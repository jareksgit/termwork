use dioxus::prelude::*;

use crate::{
    app::Route,
    components::{Info, ViewHeading},
    domain::{display_date, format_euro, Contract, Status},
    features::contracts::{list::ContractCard, monthly_euro_cents, store::ContractStore},
};

use super::metric_card::MetricCard;

#[component]
pub(crate) fn DashboardView() -> Element {
    let store = use_context::<ContractStore>();
    let today = store.today();
    let contracts = store.list();
    let active: Vec<Contract> = contracts
        .iter()
        .filter(|contract| contract.basics.status == Status::Active)
        .cloned()
        .collect();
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
        .iter()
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
            section { class: "DashboardView__hero",
                div { class: "DashboardView__heroKicker", "MONATLICHE FIXKOSTEN" }
                div { class: "DashboardView__heroTotal", "{format_euro(monthly_total)}" }
                div { class: "DashboardView__heroFoot",
                    span { class: "DashboardView__liveIndicator" }
                    span { "{active.len()} aktive Verträge" }
                    span { class: "DashboardView__heroDivider", "·" }
                    span {
                        if has_other_currencies {
                            "Nur Preise in EUR"
                        } else {
                            "Hochgerechnet pro Monat"
                        }
                    }
                }
                div { class: "DashboardView__heroArt", "↗" }
            }
            section { class: "DashboardView__metrics",
                MetricCard {
                    label: "Nächste Frist".to_string(),
                    value: next_deadline
                        .map(|(_, event)| display_date(event.date))
                        .unwrap_or_else(|| "—".to_string()),
                    note: next_deadline
                        .map(|(contract, _)| contract.basics.provider_name.as_str())
                        .unwrap_or("Keine Frist eingetragen")
                        .to_string(),
                    icon: "◷".to_string(),
                }
                MetricCard {
                    label: "Jahresbudget".to_string(),
                    value: format_euro(monthly_total * 12),
                    note: "Basierend auf aktuellen Preisen".to_string(),
                    icon: "↗".to_string(),
                }
            }
            section { class: "DashboardView__section",
                div { class: "DashboardView__sectionHeading",
                    div {
                        h2 { "Anstehende Fristen" }
                        p { "Damit nichts untergeht" }
                    }
                    Link { to: Route::Contracts {}, class: "DashboardView__link", "Alle ansehen" }
                }
                if let Some((contract, event)) = next_deadline {
                    Link {
                        to: Route::ContractDetail {
                            id: contract.id.clone(),
                        },
                        class: "DashboardView__deadline",
                        span { class: "DashboardView__deadlineSymbol", "!" }
                        div {
                            strong { "{contract.basics.provider_name}" }
                            span { "{event.kind.label()} · {display_date(event.date)}" }
                        }
                        span { class: "DashboardView__cardArrow", "→" }
                    }
                } else {
                    Info {
                        headline: "Keine Fristen in Sicht",
                        description: "Ergänze Vertragsdaten, um Fristen zu sehen.",
                    }
                }
            }
            section { class: "DashboardView__section",
                div { class: "DashboardView__sectionHeading",
                    div {
                        h2 { "Deine Verträge" }
                        if !active.is_empty() {
                            p { "{active.len()} aktiv" }
                        }
                    }
                    Link { to: Route::Contracts {}, class: "DashboardView__link", "Zur Übersicht" }
                }
                if active.is_empty() {
                    Info {
                        headline: "Keine aktiven Verträge",
                        description: "Füge einen Vertrag hinzu oder setze einen bestehenden Vertrag auf aktiv.",
                    }
                } else {
                    div { class: "DashboardView__contractList",
                        for contract in active.iter().take(3) {
                            ContractCard { contract: contract.clone() }
                        }
                    }
                }
            }
        }
    }
}
