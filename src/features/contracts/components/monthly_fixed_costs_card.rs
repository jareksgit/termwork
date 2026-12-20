use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    components::{Badge, BadgeVariant},
    features::contracts::models::format_amount,
};

use super::CostSummaryCard;

#[component]
pub(crate) fn MonthlyFixedCostsCard(
    monthly_total: u128,
    currency: String,
    active_count: usize,
    has_other_currencies: bool,
) -> Element {
    rsx! {
        CostSummaryCard {
            label: rsx! { {t!("fixed-costs")} },
            value: format_amount(monthly_total, &currency),
            status: rsx! {
                Badge { variant: BadgeVariant::Success, label: rsx! { {t!("active-contract-count", count: active_count)} }, icon: "●" }
            },
            interval: t!("billing-monthly"),
            primary_detail: has_other_currencies.then(|| t!("monthly-only-currency", currency: currency.as_str())),
            additional: rsx! {
                div { class: "CostSummaryCard__highlight",
                    span { {t!("annual-costs")} }
                    strong { "{format_amount(monthly_total * 12, &currency)}" }
                }
            },
        }
    }
}
