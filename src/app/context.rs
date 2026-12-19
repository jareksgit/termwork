use dioxus::prelude::*;
use dioxus_i18n::prelude::{use_init_i18n, I18n, I18nConfig};
use dioxus_sdk_storage::{LocalStorage, StorageBacking};

use crate::features::settings::models::{ColorScheme, Currency, DateFormat, Language};

const COLOR_SCHEME_KEY: &str = "termwork.color-scheme.v1";
const REDUCE_MOTION_KEY: &str = "termwork.reduce-motion.v1";
const CURRENCY_KEY: &str = "termwork.currency.v1";
const DATE_FORMAT_KEY: &str = "termwork.date-format.v1";
const LANGUAGE_KEY: &str = "termwork.language.v1";

#[derive(Clone, Copy)]
pub(crate) struct AppContext {
    color_scheme: Signal<ColorScheme>,
    reduce_motion: Signal<bool>,
    currency: Signal<Currency>,
    date_format: Signal<DateFormat>,
    i18n: I18n,
}

pub(crate) fn use_app_context_provider() {
    let i18n = use_init_i18n(|| {
        let default_language = if cfg!(target_arch = "wasm32") {
            Language::En
        } else {
            Language::default()
        };
        let language = LocalStorage::get(&LANGUAGE_KEY.to_string()).unwrap_or(default_language);
        let mut config =
            I18nConfig::new(language.identifier()).with_fallback(Language::default().identifier());
        for language in Language::ALL {
            config = config.with_locale((language.identifier(), language.resource()));
        }
        config
    });
    let color_scheme =
        use_signal(|| LocalStorage::get(&COLOR_SCHEME_KEY.to_string()).unwrap_or_default());
    let reduce_motion =
        use_signal(|| LocalStorage::get(&REDUCE_MOTION_KEY.to_string()).unwrap_or(true));
    let currency = use_signal(|| LocalStorage::get(&CURRENCY_KEY.to_string()).unwrap_or_default());
    let date_format =
        use_signal(|| LocalStorage::get(&DATE_FORMAT_KEY.to_string()).unwrap_or_default());

    use_context_provider(|| AppContext {
        color_scheme,
        reduce_motion,
        currency,
        date_format,
        i18n,
    });

    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        if LocalStorage::get::<Language>(&LANGUAGE_KEY.to_string()).is_some() {
            return;
        }
        let mut i18n = i18n;
        spawn(async move {
            let preferences = document::eval(
                "return navigator.languages?.length ? Array.from(navigator.languages) : [navigator.language];",
            )
            .join::<Vec<String>>()
            .await;
            let language = Language::from_browser_preferences(&preferences.unwrap_or_default());
            // A manual selection made while detection was running takes priority.
            if LocalStorage::get::<Language>(&LANGUAGE_KEY.to_string()).is_none() {
                i18n.set_language(language.identifier());
            }
        });
    });

    use_effect(move || {
        let language = i18n.language().to_string();
        document::eval(&format!("document.documentElement.lang = {language:?};"));
    });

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
    pub(crate) fn language(self) -> Language {
        let id = self.i18n.language();
        Language::ALL
            .into_iter()
            .find(|language| language.identifier() == id)
            .unwrap_or_default()
    }

    pub(crate) fn set_language(mut self, language: Language) {
        self.i18n.set_language(language.identifier());
        LocalStorage::set(LANGUAGE_KEY.to_string(), &language);
    }

    pub(crate) fn color_scheme(self) -> ColorScheme {
        (self.color_scheme)()
    }

    pub(crate) fn set_color_scheme(mut self, color_scheme: ColorScheme) {
        LocalStorage::set(COLOR_SCHEME_KEY.to_string(), &color_scheme);
        self.color_scheme.set(color_scheme);
    }

    pub(crate) fn reduce_motion(self) -> bool {
        (self.reduce_motion)()
    }

    pub(crate) fn set_reduce_motion(mut self, enabled: bool) {
        LocalStorage::set(REDUCE_MOTION_KEY.to_string(), &enabled);
        self.reduce_motion.set(enabled);
    }

    pub(crate) fn currency(self) -> Currency {
        (self.currency)()
    }

    pub(crate) fn set_currency(mut self, currency: Currency) {
        LocalStorage::set(CURRENCY_KEY.to_string(), &currency);
        self.currency.set(currency);
    }

    pub(crate) fn date_format(self) -> DateFormat {
        (self.date_format)()
    }

    pub(crate) fn set_date_format(mut self, date_format: DateFormat) {
        LocalStorage::set(DATE_FORMAT_KEY.to_string(), &date_format);
        self.date_format.set(date_format);
    }
}
