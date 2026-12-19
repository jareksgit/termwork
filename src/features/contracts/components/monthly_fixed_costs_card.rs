use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::features::contracts::models::format_amount;

use super::CostSummaryCard;

#[component]
pub(crate) fn MonthlyFixedCostsCard(
    monthly_total: u64,
    currency: String,
    active_count: usize,
    has_other_currencies: bool,
    #[props(default)] show_annual_total: bool,
) -> Element {
    rsx! {
        CostSummaryCard {
            label: rsx! { {t!("monthly-fixed-costs")} },
            value: format_amount(monthly_total, &currency),
            primary_detail: t!("active-contract-count", count: active_count),
            secondary_detail: if has_other_currencies {
                t!("monthly-only-currency", currency: currency.as_str())
            } else {
                t!("monthly-estimate")
            },
            active_indicator: true,
            additional: show_annual_total.then(|| rsx! {
                {t!("annual-equivalent", amount: format_amount(u128::from(monthly_total) * 12, &currency))}
            }),
        }
    }
}
