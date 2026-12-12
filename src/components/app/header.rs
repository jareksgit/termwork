use dioxus::prelude::*;

use crate::{
    components::base::{
        icons::{BellIcon, SettingsIcon},
        Button, ButtonVariant,
    },
    Route,
};

#[component]
pub fn AppHeader() -> Element {
    rsx! {
        header { class: "AppHeader",
            Link { to: Route::Home {}, class: "AppHeader__brand",
                div { class: "AppHeader__mark", "t" }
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
                Button {
                    variant: ButtonVariant::Icon,
                    aria_label: "Einstellungen",
                    SettingsIcon {}
                }
            }
        }
    }
}
