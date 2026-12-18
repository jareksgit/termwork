use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::features::contracts::models::format_amount;

#[component]
pub(crate) fn MonthlyFixedCostsCard(
    monthly_total: u64,
    currency: String,
    active_count: usize,
    has_other_currencies: bool,
    #[props(default)] show_annual_total: bool,
) -> Element {
    rsx! {
        section { class: "MonthlyFixedCostsCard",
            div { class: "MonthlyFixedCostsCard__label", {t!("monthly-fixed-costs")} }
            div { class: "MonthlyFixedCostsCard__total", "{format_amount(monthly_total, &currency)}" }
            div { class: "MonthlyFixedCostsCard__footer",
                span { class: "MonthlyFixedCostsCard__indicator" }
                span { {t!("active-contract-count", count: active_count)} }
                span { class: "MonthlyFixedCostsCard__divider", "·" }
                span {
                    if has_other_currencies {
                        {t!("monthly-only-currency", currency: currency.as_str())}
                    } else {
                        {t!("monthly-estimate")}
                    }
                }
            }
            if show_annual_total {
                div { class: "MonthlyFixedCostsCard__annualTotal",
                    {t!("annual-equivalent", amount: format_amount(monthly_total * 12, &currency))}
                }
            }
            div { class: "MonthlyFixedCostsCard__art", "↗" }
        }
    }
}
