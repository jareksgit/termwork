use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::Route,
    components::{icons::SettingsIcon, ButtonLink, ButtonVariant},
};

#[component]
pub fn AppHeader(navigation: Element) -> Element {
    rsx! {
        header { class: "AppHeader",
            Link { to: Route::Home {}, class: "AppHeader__brand",
                img {
                    class: "AppHeader__mark",
                    src: asset!("/assets/icons/fristen-icon.svg"),
                    alt: "",
                }
                div { class: "AppHeader__brandCopy",
                    strong { "termwork" }
                    span { {t!("app-tagline")} }
                }
            }
            {navigation}
            div { class: "AppHeader__actions",
                ButtonLink {
                    to: Route::Settings {},
                    variant: ButtonVariant::Icon,
                    aria_label: t!("settings"),
                    SettingsIcon {}
                }
            }
        }
    }
}
