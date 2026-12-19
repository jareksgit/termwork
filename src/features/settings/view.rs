use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::{AppContext, Route},
    components::{
        Button, ButtonVariant, Dialog, Notification, SegmentControl, SegmentOption, Select,
        SelectOption, Toggle, ViewHeading,
    },
    features::contracts::store::ContractStore,
};

use super::backup::DataManagement;
use super::models::{ColorScheme, Currency, DateFormat, Language};

const TITLE_ID: &str = "settings-dialog-title";

#[component]
pub(crate) fn SettingsView() -> Element {
    let app_context = use_context::<AppContext>();
    let store = use_context::<ContractStore>();
    let mut is_draft_toast_visible = use_context::<Signal<bool>>();
    let mut closing = use_signal(|| false);
    let nav = use_navigator();

    rsx! {
        Dialog {
            title_id: TITLE_ID,
            is_closing: closing(),
            on_dismiss: move |_| closing.set(true),
            on_close_animation_end: move |_| {
                if closing() {
                    if nav.can_go_back() {
                        nav.go_back();
                    } else {
                        nav.replace(Route::Home {});
                    }
                }
            },
            header: rsx! {
                ViewHeading {
                    title_id: TITLE_ID,
                    title: t!("settings"),
                    subtitle: t!("settings-subtitle"),
                }
            },
            content: rsx! {
                div { class: "SettingsView",
                    section { class: "SettingsView__section",
                        div { class: "SettingsView__sectionHeading",
                            h2 { {t!("appearance")} }
                            p { {t!("appearance-help")} }
                        }
                        SegmentControl {
                            id: "settings-theme",
                            label: t!("color-scheme"),
                            value: app_context.color_scheme().as_str(),
                            options: vec![
                                SegmentOption { value: ColorScheme::System.as_str().to_string(), label: rsx! { {t!("system")} } },
                                SegmentOption { value: ColorScheme::Light.as_str().to_string(), label: rsx! { {t!("light")} } },
                                SegmentOption { value: ColorScheme::Dark.as_str().to_string(), label: rsx! { {t!("dark")} } },
                            ],
                            on_value_change: move |value: String| {
                                if let Some(color_scheme) = ColorScheme::from_value(&value) {
                                    app_context.set_color_scheme(color_scheme);
                                }
                            },
                        }
                        Toggle {
                            label: t!("reduce-motion"),
                            description: t!("reduce-motion-help"),
                            value: app_context.reduce_motion(),
                            on_change: move |enabled| app_context.set_reduce_motion(enabled),
                        }
                    }

                    section { class: "SettingsView__section",
                        div { class: "SettingsView__sectionHeading",
                            h2 { {t!("language-format")} }
                            p { {t!("language-format-help")} }
                        }
                        div { class: "SettingsView__grid",
                            label { class: "SettingsView__field",
                                span { {t!("language")} }
                                Select {
                                    id: "settings-language",
                                    aria_label: t!("language"),
                                    value: app_context.language().as_str(),
                                    options: Language::ALL.map(|language| SelectOption::new(language.as_str(), language.label())).to_vec(),
                                    on_value_change: move |value: String| {
                                        if let Some(language) = Language::from_value(&value) {
                                            app_context.set_language(language);
                                        }
                                    },
                                }
                            }
                            label { class: "SettingsView__field",
                                span { {t!("currency")} }
                                Select {
                                    id: "settings-currency",
                                    aria_label: t!("currency"),
                                    value: app_context.currency().as_str(),
                                    options: Currency::ALL.map(|currency| SelectOption::new(currency.as_str(), currency.label())).to_vec(),
                                    on_value_change: move |value: String| {
                                        if let Some(currency) = Currency::from_value(&value) {
                                            app_context.set_currency(currency);
                                        }
                                    },
                                }
                            }
                            label { class: "SettingsView__field",
                                span { {t!("date-format")} }
                                Select {
                                    id: "settings-date-format",
                                    aria_label: t!("date-format"),
                                    value: app_context.date_format().as_str(),
                                    options: vec![
                                        SelectOption::new(DateFormat::Localized.as_str(), t!("date-example")),
                                        SelectOption::new(DateFormat::Iso.as_str(), "2026-12-13"),
                                    ],
                                    on_value_change: move |value: String| {
                                        if let Some(date_format) = DateFormat::from_value(&value) {
                                            app_context.set_date_format(date_format);
                                        }
                                    },
                                }
                            }
                        }
                    }

                    section { class: "SettingsView__section",
                        div { class: "SettingsView__sectionHeading",
                            h2 { {t!("privacy-data")} }
                            p { {t!("privacy-data-help")} }
                        }
                        Notification {
                            headline: t!("local-storage"),
                            description: t!("local-storage-help"),
                        }
                        Toggle {
                            label: t!("mock-data"),
                            description: t!("mock-data-help"),
                            value: store.uses_mock_data(),
                            on_change: move |enabled| {
                                store.set_mock_data(enabled);
                                is_draft_toast_visible.set(false);
                            },
                        }
                    }
                    DataManagement {}
                }
                div { class: "Dialog__actions Dialog__actions--end",
                    Button {
                        variant: ButtonVariant::Soft,
                        onclick: move |_| closing.set(true),
                        {t!("close")}
                    }
                }
            },
        }
    }
}
