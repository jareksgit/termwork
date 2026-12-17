use dioxus::prelude::*;
use dioxus_sdk_storage::{LocalStorage, StorageBacking};
use serde::{Deserialize, Serialize};

const COLOR_SCHEME_KEY: &str = "termwork.color-scheme.v1";

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ColorScheme {
    #[default]
    System,
    Light,
    Dark,
}

impl ColorScheme {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub(crate) fn from_value(value: &str) -> Option<Self> {
        match value {
            "system" => Some(Self::System),
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct AppContext {
    color_scheme: Signal<ColorScheme>,
}

pub(crate) fn use_app_context_provider() {
    let color_scheme =
        use_signal(|| LocalStorage::get(&COLOR_SCHEME_KEY.to_string()).unwrap_or_default());

    use_context_provider(|| AppContext { color_scheme });

    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        let (light_media, dark_media) = match color_scheme() {
            ColorScheme::System => (
                "(prefers-color-scheme: light)",
                "(prefers-color-scheme: dark)",
            ),
            ColorScheme::Light => ("all", "not all"),
            ColorScheme::Dark => ("not all", "all"),
        };
        document::eval(&format!(
            "document.getElementById('theme-color-light')?.setAttribute('media', {light_media:?});\n\
             document.getElementById('theme-color-dark')?.setAttribute('media', {dark_media:?});"
        ));
    });
}

impl AppContext {
    pub(crate) fn color_scheme(self) -> ColorScheme {
        (self.color_scheme)()
    }

    pub(crate) fn set_color_scheme(mut self, color_scheme: ColorScheme) {
        LocalStorage::set(COLOR_SCHEME_KEY.to_string(), &color_scheme);
        self.color_scheme.set(color_scheme);
    }
}
