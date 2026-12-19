use chrono::NaiveDate;
use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::{AppContext, Route},
    components::{Badge, BadgeVariant},
    features::contracts::models::{days_remaining, Contract, TermEvent},
};

#[component]
pub(crate) fn UpcomingDeadlineCard(
    contract: Contract,
    event: TermEvent,
    today: NaiveDate,
) -> Element {
    let date_format = use_context::<AppContext>().date_format();
    let days = (event.date - today).num_days();
    let variant = match days {
        0..=7 => BadgeVariant::Danger,
        8..=30 => BadgeVariant::Warning,
        _ => BadgeVariant::Neutral,
    };

    rsx! {
        Link {
            to: Route::ContractDetail { id: contract.id.clone() },
            class: "UpcomingDeadlines__card",
            div { class: "UpcomingDeadlines__heading",
                strong { class: "UpcomingDeadlines__provider", "{contract.basics.provider_name}" }
                Badge { variant, label: days_remaining(event.date, today) }
            }
            div { class: "UpcomingDeadlines__event",
                span { "{event.kind.label()}" }
                strong { "{date_format.display_date(event.date)}" }
            }
            if days < 0 {
                p { class: "UpcomingDeadlines__explanation",
                    if let Some(end) = contract.term_deadlines.calculate(today, contract.basics.status).final_end {
                        {t!("contract-end-date", date: date_format.display_date(end))}
                    } else {
                        {t!("expired-deadline-help")}
                    }
                }
            }
        }
    }
}
