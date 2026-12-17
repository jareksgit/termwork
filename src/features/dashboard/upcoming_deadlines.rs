use dioxus::prelude::*;

use crate::{
    app::Route,
    components::Info,
    domain::{display_date, Contract, TermEvent},
};

#[component]
pub(super) fn UpcomingDeadlines(
    #[props(!optional)] deadline: Option<(Contract, TermEvent)>,
) -> Element {
    rsx! {
        section { class: "DashboardView__section",
            div { class: "DashboardView__sectionHeading",
                div {
                    h2 { "Anstehende Fristen" }
                    p { "Damit nichts untergeht" }
                }
                Link { to: Route::Contracts {}, class: "DashboardView__link", "Alle ansehen" }
            }
            if let Some((contract, event)) = deadline {
                Link {
                    to: Route::ContractDetail { id: contract.id.clone() },
                    class: "UpcomingDeadlines__card",
                    span { class: "UpcomingDeadlines__symbol", "!" }
                    div {
                        strong { "{contract.basics.provider_name}" }
                        span { "{event.kind.label()} · {display_date(event.date)}" }
                    }
                    span { class: "UpcomingDeadlines__arrow", "→" }
                }
            } else {
                Info {
                    headline: "Keine Fristen in Sicht",
                    description: "Ergänze Vertragsdaten, um Fristen zu sehen.",
                }
            }
        }
    }
}
