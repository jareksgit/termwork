use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::app::AppContext;
use crate::features::contracts::models::{Contract, TermEvent};

use super::metric_card::MetricCard;

#[component]
pub(super) fn NextDeadlineCard(
    #[props(!optional)] deadline: Option<(Contract, TermEvent)>,
) -> Element {
    let date_format = use_context::<AppContext>().date_format();
    rsx! {
        MetricCard {
            label: t!("next-deadline"),
            value: deadline
                .as_ref()
                .map(|(_, event)| date_format.display_date(event.date))
                .unwrap_or_else(|| "—".to_string()),
            note: deadline
                .map(|(contract, _)| contract.basics.provider_name)
                .unwrap_or_else(|| t!("no-deadline")),
            icon: "◷".to_string(),
        }
    }
}
