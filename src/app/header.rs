use dioxus::prelude::*;

use crate::{
    app::Route,
    components::{
        icons::{BellIcon, SettingsIcon},
        Button, ButtonLink, ButtonVariant,
    },
};

#[component]
pub fn AppHeader() -> Element {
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
                    span { "Verträge im Blick" }
                }
            }
            div { class: "AppHeader__actions",
                Button {
                    variant: ButtonVariant::Icon,
                    aria_label: "Benachrichtigungen",
                    BellIcon {}
                }
                ButtonLink {
                    to: Route::Settings {},
                    variant: ButtonVariant::Icon,
                    aria_label: "Einstellungen",
                    SettingsIcon {}
                }
            }
        }
    }
}
