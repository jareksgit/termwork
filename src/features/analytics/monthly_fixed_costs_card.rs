use dioxus::prelude::*;

use crate::domain::format_euro;

#[component]
pub(crate) fn MonthlyFixedCostsCard(
    monthly_total: u64,
    active_count: usize,
    has_other_currencies: bool,
    #[props(default)] show_annual_total: bool,
) -> Element {
    rsx! {
        section { class: "MonthlyFixedCostsCard",
            div { class: "MonthlyFixedCostsCard__label", "MONATLICHE FIXKOSTEN" }
            div { class: "MonthlyFixedCostsCard__total", "{format_euro(monthly_total)}" }
            div { class: "MonthlyFixedCostsCard__footer",
                span { class: "MonthlyFixedCostsCard__indicator" }
                span { "{active_count} aktive Verträge" }
                span { class: "MonthlyFixedCostsCard__divider", "·" }
                span {
                    if has_other_currencies {
                        "Nur Preise in EUR"
                    } else {
                        "Hochgerechnet pro Monat"
                    }
                }
            }
            if show_annual_total {
                div { class: "MonthlyFixedCostsCard__annualTotal",
                    "entspricht {format_euro(monthly_total * 12)} pro Jahr"
                }
            }
            div { class: "MonthlyFixedCostsCard__art", "↗" }
        }
    }
}
