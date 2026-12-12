use dioxus::prelude::*;

use super::dialog::DialogState;
use crate::{
    components::base::{
        icons::{FileChartColumnIcon, FileTextIcon, HouseIcon, PlusIcon},
        Button, ButtonVariant,
    },
    Route,
};

#[component]
pub fn AppNav() -> Element {
    let active_route = use_route::<Route>();
    let home_active = matches!(&active_route, Route::Home {});
    let contracts_active = matches!(
        &active_route,
        Route::Contracts {} | Route::ContractDetail { .. } | Route::NewContract {}
    );
    let analytics_active = matches!(&active_route, Route::Analytics {});
    let is_new_contract_route = matches!(&active_route, Route::NewContract {});
    let mut new_contract_modal_state = use_context::<Signal<DialogState>>();
    let mut is_draft_toast_visible = use_context::<Signal<bool>>();

    rsx! {
        div { class: "AppNav",
            nav { class: "AppNav__pill", "aria-label": "Hauptnavigation",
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
                    if !is_new_contract_route {
                        new_contract_modal_state.set(DialogState::Open);
                        is_draft_toast_visible.set(false);
                    }
                },
                PlusIcon {}
            }
        }
    }
}
