use dioxus::prelude::*;

use crate::{
    app::{AppContext, ColorScheme, Route},
    components::{
        Button, ButtonVariant, Dialog, SegmentControl, SegmentOption, Select, SelectOption, Toggle,
        ViewHeading,
    },
    domain::categories,
    features::contracts::store::ContractStore,
};

const TITLE_ID: &str = "settings-dialog-title";

#[component]
pub(crate) fn SettingsView() -> Element {
    let app_context = use_context::<AppContext>();
    let store = use_context::<ContractStore>();
    let mut is_draft_toast_visible = use_context::<Signal<bool>>();
    let mut closing = use_signal(|| false);
    let mut accent = use_signal(|| "forest".to_string());
    let mut language = use_signal(|| "de".to_string());
    let mut currency = use_signal(|| "EUR".to_string());
    let mut date_format = use_signal(|| "localized".to_string());
    let mut week_start = use_signal(|| "monday".to_string());
    let mut in_app_reminders = use_signal(|| true);
    let mut email_reminders = use_signal(|| false);
    let mut monthly_summary = use_signal(|| true);
    let mut reminder_lead_time = use_signal(|| "14".to_string());
    let mut default_billing_cycle = use_signal(|| "monthly".to_string());
    let mut reduce_motion = use_signal(|| false);
    let mut compact_lists = use_signal(|| false);
    let categories = categories();
    let initial_category = categories
        .first()
        .map(|category| category.id.clone())
        .unwrap_or_default();
    let mut default_category = use_signal(|| initial_category);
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
                    title: "Einstellungen",
                    subtitle: "Passe termwork an deine Arbeitsweise an.",
                }
            },
            content: rsx! {
                div { class: "SettingsView",
                    section { class: "SettingsView__section",
                        div { class: "SettingsView__sectionHeading",
                            h2 { "Darstellung" }
                            p { "Farben und Verhalten der Oberfläche." }
                        }
                        SegmentControl {
                            id: "settings-theme",
                            label: "Farbschema",
                            value: app_context.color_scheme().as_str(),
                            options: vec![
                                SegmentOption { value: ColorScheme::System.as_str().to_string(), label: rsx! { "System" } },
                                SegmentOption { value: ColorScheme::Light.as_str().to_string(), label: rsx! { "Hell" } },
                                SegmentOption { value: ColorScheme::Dark.as_str().to_string(), label: rsx! { "Dunkel" } },
                            ],
                            on_value_change: move |value: String| {
                                if let Some(color_scheme) = ColorScheme::from_value(&value) {
                                    app_context.set_color_scheme(color_scheme);
                                }
                            },
                        }
                        div { class: "SettingsView__grid",
                            label { class: "SettingsView__field",
                                span { "Akzentfarbe" }
                                Select {
                                    id: "settings-accent",
                                    aria_label: "Akzentfarbe",
                                    value: accent(),
                                    options: vec![
                                        SelectOption::new("forest", "Waldgrün"),
                                        SelectOption::new("ocean", "Ozeanblau"),
                                        SelectOption::new("plum", "Pflaume"),
                                    ],
                                    on_value_change: move |value| accent.set(value),
                                }
                            }
                            Toggle {
                                label: "Bewegungen reduzieren".to_string(),
                                description: "Animationen und Übergänge minimieren.".to_string(),
                                value: reduce_motion(),
                                on_change: move |enabled| reduce_motion.set(enabled),
                            }
                            Toggle {
                                label: "Kompakte Listen".to_string(),
                                description: "Vertragsübersichten dichter darstellen.".to_string(),
                                value: compact_lists(),
                                on_change: move |enabled| compact_lists.set(enabled),
                            }
                        }
                    }

                    section { class: "SettingsView__section",
                        div { class: "SettingsView__sectionHeading",
                            h2 { "Sprache & Format" }
                            p { "Lege fest, wie Zahlen und Termine angezeigt werden." }
                        }
                        div { class: "SettingsView__grid",
                            label { class: "SettingsView__field",
                                span { "Sprache" }
                                Select {
                                    id: "settings-language",
                                    aria_label: "Sprache",
                                    value: language(),
                                    options: vec![
                                        SelectOption::new("de", "Deutsch"),
                                        SelectOption::new("en", "English"),
                                    ],
                                    on_value_change: move |value| language.set(value),
                                }
                            }
                            label { class: "SettingsView__field",
                                span { "Währung" }
                                Select {
                                    id: "settings-currency",
                                    aria_label: "Währung",
                                    value: currency(),
                                    options: vec![
                                        SelectOption::new("EUR", "Euro (€)"),
                                        SelectOption::new("USD", "US-Dollar ($)"),
                                        SelectOption::new("GBP", "Pfund (£)"),
                                    ],
                                    on_value_change: move |value| currency.set(value),
                                }
                            }
                            label { class: "SettingsView__field",
                                span { "Datumsformat" }
                                Select {
                                    id: "settings-date-format",
                                    aria_label: "Datumsformat",
                                    value: date_format(),
                                    options: vec![
                                        SelectOption::new("localized", "13.12.2026"),
                                        SelectOption::new("iso", "2026-12-13"),
                                    ],
                                    on_value_change: move |value| date_format.set(value),
                                }
                            }
                            label { class: "SettingsView__field",
                                span { "Wochenbeginn" }
                                Select {
                                    id: "settings-week-start",
                                    aria_label: "Wochenbeginn",
                                    value: week_start(),
                                    options: vec![
                                        SelectOption::new("monday", "Montag"),
                                        SelectOption::new("sunday", "Sonntag"),
                                    ],
                                    on_value_change: move |value| week_start.set(value),
                                }
                            }
                        }
                    }

                    section { class: "SettingsView__section",
                        div { class: "SettingsView__sectionHeading",
                            h2 { "Erinnerungen" }
                            p { "Wähle, wie termwork dich an Kündigungsfristen erinnert." }
                        }
                        label { class: "SettingsView__field",
                            span { "Erste Erinnerung" }
                            Select {
                                id: "settings-reminder-lead-time",
                                aria_label: "Tage vor der Kündigungsfrist",
                                value: reminder_lead_time(),
                                options: vec![
                                    SelectOption::new("3", "3 Tage vorher"),
                                    SelectOption::new("7", "7 Tage vorher"),
                                    SelectOption::new("14", "14 Tage vorher"),
                                    SelectOption::new("30", "30 Tage vorher"),
                                ],
                                on_value_change: move |value| reminder_lead_time.set(value),
                            }
                        }
                        Toggle {
                            label: "In-App-Erinnerungen".to_string(),
                            description: "Hinweise direkt in termwork anzeigen.".to_string(),
                            value: in_app_reminders(),
                            on_change: move |enabled| in_app_reminders.set(enabled),
                        }
                        Toggle {
                            label: "E-Mail-Erinnerungen".to_string(),
                            description: "Fristen zusätzlich per E-Mail erhalten.".to_string(),
                            value: email_reminders(),
                            on_change: move |enabled| email_reminders.set(enabled),
                        }
                        Toggle {
                            label: "Monatliche Kostenübersicht".to_string(),
                            description: "Eine kurze Zusammenfassung deiner Fixkosten anzeigen.".to_string(),
                            value: monthly_summary(),
                            on_change: move |enabled| monthly_summary.set(enabled),
                        }
                    }

                    section { class: "SettingsView__section",
                        div { class: "SettingsView__sectionHeading",
                            h2 { "Vertragsvorgaben" }
                            p { "Vorauswahl für neu angelegte Verträge." }
                        }
                        div { class: "SettingsView__grid",
                            label { class: "SettingsView__field",
                                span { "Standardkategorie" }
                                Select {
                                    id: "settings-default-category",
                                    aria_label: "Standardkategorie",
                                    value: default_category(),
                                    options: categories.iter()
                                        .map(|category| SelectOption::new(category.id.clone(), category.name.clone()))
                                        .collect(),
                                    on_value_change: move |value| default_category.set(value),
                                }
                            }
                            label { class: "SettingsView__field",
                                span { "Zahlungsintervall" }
                                Select {
                                    id: "settings-default-billing-cycle",
                                    aria_label: "Standard-Zahlungsintervall",
                                    value: default_billing_cycle(),
                                    options: vec![
                                        SelectOption::new("monthly", "Monatlich"),
                                        SelectOption::new("quarterly", "Vierteljährlich"),
                                        SelectOption::new("semi_annual", "Halbjährlich"),
                                        SelectOption::new("yearly", "Jährlich"),
                                    ],
                                    on_value_change: move |value| default_billing_cycle.set(value),
                                }
                            }
                        }
                    }

                    section { class: "SettingsView__section",
                        div { class: "SettingsView__sectionHeading",
                            h2 { "Datenschutz & Daten" }
                            p { "Kontrolliere, wie deine Vertragsdaten behandelt werden." }
                        }
                        div { class: "SettingsView__notice",
                            strong { "Lokaler Speicher" }
                            p { "Deine Verträge werden lokal in dieser App gespeichert." }
                        }
                        Toggle {
                            label: "Mockdaten verwenden".to_string(),
                            description: "Zeigt Beispielverträge. Änderungen im Mockmodus gehen beim Neuladen verloren.".to_string(),
                            value: store.uses_mock_data(),
                            on_change: move |enabled| {
                                store.set_mock_data(enabled);
                                is_draft_toast_visible.set(false);
                            },
                        }
                        Toggle {
                            label: "Vor dem Löschen nachfragen".to_string(),
                            description: "Löschvorgänge immer erst bestätigen.".to_string(),
                            value: store.confirms_deletion(),
                            on_change: move |enabled| store.set_confirm_delete(enabled),
                        }
                    }
                }
                div { class: "Dialog__actions Dialog__actions--end",
                    Button {
                        variant: ButtonVariant::Soft,
                        onclick: move |_| closing.set(true),
                        "Schließen"
                    }
                }
            },
        }
    }
}
