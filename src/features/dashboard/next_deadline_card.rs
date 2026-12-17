use dioxus::prelude::*;

use crate::domain::{display_date, Contract, TermEvent};

use super::metric_card::MetricCard;

#[component]
pub(super) fn NextDeadlineCard(
    #[props(!optional)] deadline: Option<(Contract, TermEvent)>,
) -> Element {
    rsx! {
        MetricCard {
            label: "Nächste Frist".to_string(),
            value: deadline
                .as_ref()
                .map(|(_, event)| display_date(event.date))
                .unwrap_or_else(|| "—".to_string()),
            note: deadline
                .map(|(contract, _)| contract.basics.provider_name)
                .unwrap_or_else(|| "Keine Frist eingetragen".to_string()),
            icon: "◷".to_string(),
        }
    }
}
