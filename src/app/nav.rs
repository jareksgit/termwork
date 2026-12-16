use dioxus::prelude::*;

use crate::{
    app::Route,
    components::{
        icons::{FileChartColumnIcon, FileTextIcon, HouseIcon, PlusIcon},
        Button, ButtonVariant,
    },
};

#[component]
pub fn AppNav() -> Element {
    let active_route = use_route::<Route>();
    let home_active = matches!(&active_route, Route::Home {});
    let contracts_active = matches!(
        &active_route,
        Route::Contracts {} | Route::ContractDetail { .. } | Route::ContractEdit { .. }
    );
    let analytics_active = matches!(&active_route, Route::Analytics {});
    let nav = use_navigator();

    rsx! {
        div { class: "AppNav",
            nav { class: "AppNav__links", "aria-label": "Hauptnavigation",
                Link {
                    to: Route::Home {},
                    class: if home_active { "AppNav__link AppNav__link--active" } else { "AppNav__link" },
                    aria_label: "Übersicht",
                    HouseIcon {}
                    span { class: "AppNav__label", "Übersicht" }
                }
                Link {
                    to: Route::Contracts {},
                    class: if contracts_active { "AppNav__link AppNav__link--active" } else { "AppNav__link" },
                    aria_label: "Verträge",
                    FileTextIcon {}
                    span { class: "AppNav__label", "Verträge" }
                }
                Link {
                    to: Route::Analytics {},
                    class: if analytics_active { "AppNav__link AppNav__link--active" } else { "AppNav__link" },
                    aria_label: "Analyse",
                    FileChartColumnIcon {}
                    span { class: "AppNav__label", "Analyse" }
                }
            }
            Button {
                variant: ButtonVariant::Floating,
                aria_label: "Vertrag hinzufügen",
                onclick: move |_| {
                    nav.push(Route::ContractEdit { id: None, section: None });
                },
                PlusIcon {}
                span { class: "AppNav__addLabel", "Vertrag hinzufügen" }
            }
        }
    }
}
