use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::features::contracts::models::format_amount;

use super::metric_card::MetricCard;

#[component]
pub(super) fn AnnualBudgetCard(monthly_total: u64, currency: String) -> Element {
    rsx! {
        MetricCard {
            label: t!("annual-budget"),
            value: format_amount(monthly_total * 12, &currency),
            note: t!("based-on-prices"),
            icon: "↗".to_string(),
        }
    }
}
