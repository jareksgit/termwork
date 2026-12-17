use dioxus::prelude::*;

use crate::domain::format_euro;

use super::metric_card::MetricCard;

#[component]
pub(super) fn AnnualBudgetCard(monthly_total: u64) -> Element {
    rsx! {
        MetricCard {
            label: "Jahresbudget".to_string(),
            value: format_euro(monthly_total * 12),
            note: "Basierend auf aktuellen Preisen".to_string(),
            icon: "↗".to_string(),
        }
    }
}
