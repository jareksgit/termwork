use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::{AppContext, Route},
    components::Notification,
    features::contracts::models::{Contract, TermEvent},
};

#[component]
pub(super) fn UpcomingDeadlines(
    #[props(!optional)] deadline: Option<(Contract, TermEvent)>,
) -> Element {
    let date_format = use_context::<AppContext>().date_format();
    rsx! {
        section { class: "DashboardView__section",
            div { class: "DashboardView__sectionHeading",
                div {
                    h2 { {t!("upcoming-deadlines")} }
                    p { {t!("upcoming-subtitle")} }
                }
                Link { to: Route::Contracts {}, class: "DashboardView__link", {t!("see-all")} }
            }
            if let Some((contract, event)) = deadline {
                Link {
                    to: Route::ContractDetail { id: contract.id.clone() },
                    class: "UpcomingDeadlines__card",
                    span { class: "UpcomingDeadlines__symbol", "!" }
                    div {
                        strong { "{contract.basics.provider_name}" }
                        span { "{event.kind.label()} · {date_format.display_date(event.date)}" }
                    }
                    span { class: "UpcomingDeadlines__arrow", "→" }
                }
            } else {
                Notification {
                    headline: t!("no-upcoming-deadlines"),
                    description: t!("no-upcoming-deadlines-help"),
                }
            }
        }
    }
}
