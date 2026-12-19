use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::Route,
    components::{
        icons::{AnalyticsIcon, ContractsIcon, DashboardIcon, PlusIcon},
        Button, ButtonVariant,
    },
    features::contracts::edit::ContractCreateActions,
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
            if matches!(active_route, Route::ContractEdit { id: None, .. }) {
                ContractCreateActions {}
            } else {
                nav { class: "AppNav__links", "aria-label": t!("main-navigation"),
                    Link {
                        to: Route::Home {},
                        class: if home_active { "AppNav__link AppNav__link--active" } else { "AppNav__link" },
                        aria_label: t!("overview"),
                        DashboardIcon {}
                        span { class: "AppNav__label", {t!("overview")} }
                    }
                    Link {
                        to: Route::Contracts {},
                        class: if contracts_active { "AppNav__link AppNav__link--active" } else { "AppNav__link" },
                        aria_label: t!("contracts"),
                        ContractsIcon {}
                        span { class: "AppNav__label", {t!("contracts")} }
                    }
                    Link {
                        to: Route::Analytics {},
                        class: if analytics_active { "AppNav__link AppNav__link--active" } else { "AppNav__link" },
                        aria_label: t!("analytics"),
                        AnalyticsIcon {}
                        span { class: "AppNav__label", {t!("analytics")} }
                    }
                }
                Button {
                    variant: ButtonVariant::Floating,
                    aria_label: t!("contract-add"),
                    onclick: move |_| {
                        nav.push(Route::ContractEdit { id: None, section: None });
                    },
                    PlusIcon {}
                    span { class: "AppNav__addLabel", {t!("contract-add")} }
                }
            }
        }
    }
}
