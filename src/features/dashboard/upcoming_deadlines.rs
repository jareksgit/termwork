use chrono::NaiveDate;
use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    components::Notification,
    features::contracts::{
        components::UpcomingDeadlineCard,
        models::{Contract, TermEvent},
    },
};

#[component]
pub(super) fn UpcomingDeadlines(
    deadlines: Vec<(Contract, TermEvent)>,
    today: NaiveDate,
    #[props(default)] expired: bool,
) -> Element {
    rsx! {
        section { class: "DashboardView__section",
            div { class: "DashboardView__sectionHeading",
                h2 { if expired { {t!("expired-deadlines")} } else { {t!("upcoming-deadlines")} } }
            }
            if deadlines.is_empty() {
                Notification {
                    headline: t!("no-upcoming-deadlines"),
                    description: t!("no-upcoming-deadlines-help"),
                }
            } else {
                div { class: "UpcomingDeadlines__list",
                    for (contract, event) in deadlines {
                        UpcomingDeadlineCard { key: "{contract.id}", contract, event, today }
                    }
                }
            }
        }
    }
}
