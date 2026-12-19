use chrono::NaiveDate;
use dioxus_i18n::{
    t,
    unic_langid::{langid, LanguageIdentifier},
};
use serde::{Deserialize, Serialize};

use crate::features::contracts::models::parse_date;

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Language {
    #[default]
    De,
    En,
}

impl Language {
    pub(crate) const ALL: [Self; 2] = [Self::De, Self::En];

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::De => "de",
            Self::En => "en",
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::De => "Deutsch",
            Self::En => "English",
        }
    }

    pub(crate) fn identifier(self) -> LanguageIdentifier {
        match self {
            Self::De => langid!("de-DE"),
            Self::En => langid!("en-GB"),
        }
    }

    pub(crate) fn resource(self) -> &'static str {
        match self {
            Self::De => include_str!("../../../locales/de.ftl"),
            Self::En => include_str!("../../../locales/en.ftl"),
        }
    }

    pub(crate) fn from_value(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|language| language.as_str() == value)
    }

    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn from_browser_preferences(preferences: &[String]) -> Self {
        preferences
            .iter()
            .find_map(|locale| {
                let identifier: LanguageIdentifier = locale.parse().ok()?;
                Self::from_value(identifier.language.as_str())
            })
            .unwrap_or(Self::En)
    }
}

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

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum Currency {
    #[default]
    Eur,
    Usd,
    Gbp,
}

impl Currency {
    pub(crate) const ALL: [Self; 3] = [Self::Eur, Self::Usd, Self::Gbp];

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Eur => "EUR",
            Self::Usd => "USD",
            Self::Gbp => "GBP",
        }
    }

    pub(crate) fn label(self) -> String {
        match self {
            Self::Eur => t!("currency-eur"),
            Self::Usd => t!("currency-usd"),
            Self::Gbp => t!("currency-gbp"),
        }
    }

    pub(crate) fn from_value(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|currency| currency.as_str() == value)
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum DateFormat {
    #[default]
    Localized,
    Iso,
}

impl DateFormat {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Localized => "localized",
            Self::Iso => "iso",
        }
    }

    pub(crate) fn from_value(value: &str) -> Option<Self> {
        match value {
            "localized" => Some(Self::Localized),
            "iso" => Some(Self::Iso),
            _ => None,
        }
    }

    pub(crate) fn display_date(self, date: NaiveDate) -> String {
        match self {
            Self::Localized => date.format(&t!("date-pattern")).to_string(),
            Self::Iso => date.format("%Y-%m-%d").to_string(),
        }
    }

    pub(crate) fn format_date(self, value: &str) -> String {
        parse_date(value).map_or_else(|| value.to_string(), |date| self.display_date(date))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus_i18n::fluent::{FluentArgs, FluentBundle, FluentResource};
    use std::collections::BTreeSet;

    #[test]
    fn browser_preferences_match_supported_languages_in_order() {
        let preferences = ["fr-FR", "en-US", "de-AT"].map(str::to_string);
        assert!(Language::from_browser_preferences(&preferences) == Language::En);
        let preferences = ["de-CH", "en-GB"].map(str::to_string);
        assert!(Language::from_browser_preferences(&preferences) == Language::De);
        assert!(Language::from_browser_preferences(&["ja-JP".to_string()]) == Language::En);
        assert!(Language::from_browser_preferences(&[]) == Language::En);
    }

    fn message_keys(resource: &str) -> BTreeSet<&str> {
        resource
            .lines()
            .filter(|line| !line.starts_with(char::is_whitespace) && !line.starts_with('#'))
            .filter_map(|line| line.split_once(" = ").map(|(key, _)| key))
            .collect()
    }

    #[test]
    fn every_language_has_valid_translations_for_all_messages() {
        let keys = message_keys(Language::default().resource());
        for language in Language::ALL {
            let resource = language.resource();
            assert_eq!(message_keys(resource), keys, "{}", language.as_str());

            let mut bundle = FluentBundle::new(vec![language.identifier()]);
            bundle
                .add_resource(FluentResource::try_new(resource.to_string()).unwrap())
                .unwrap();

            let mut args = FluentArgs::new();
            for name in [
                "amount", "channel", "currency", "cycle", "date", "deadline", "duration", "event",
                "first", "label", "method", "notice", "provider", "renewal", "section", "term",
            ] {
                args.set(name, "example");
            }
            for count in [0, 1, 2] {
                for name in [
                    "count", "current", "total", "day", "days", "filtered", "index",
                ] {
                    args.set(name, count);
                }
                for &key in &keys {
                    let message = bundle.get_message(key).unwrap();
                    let mut errors = Vec::new();
                    let value =
                        bundle.format_pattern(message.value().unwrap(), Some(&args), &mut errors);
                    assert!(
                        errors.is_empty(),
                        "{} / {key}: {errors:?}",
                        language.as_str()
                    );
                    assert!(!value.is_empty(), "{} / {key}", language.as_str());
                }
            }
        }
    }
}
