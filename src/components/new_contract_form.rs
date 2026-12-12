use dioxus::prelude::*;

use crate::{
    components::base::{
        Button, ButtonLink, ButtonVariant, Disclosure, Input, Select, SelectOption,
    },
    domain::{Category, ContractStatus},
    Route,
};

#[derive(Clone, PartialEq)]
pub struct NewContractDraft {
    pub provider: String,
    pub category_id: String,
    pub status: String,
    pub amount: String,
    pub billing_cycle: String,
    pub start_date: String,
    pub minimum_term: String,
    pub notice_period: String,
    pub notice_unit: String,
    pub auto_renew: String,
    pub contract_number: String,
    pub customer_number: String,
    pub show_promo: bool,
    pub promo_amount: String,
    pub promo_date: String,
    pub is_dirty: bool,
}

impl Default for NewContractDraft {
    fn default() -> Self {
        Self {
            provider: String::new(),
            category_id: "telecom".to_string(),
            status: ContractStatus::Active.value().to_string(),
            amount: String::new(),
            billing_cycle: "monthly".to_string(),
            start_date: String::new(),
            minimum_term: "12".to_string(),
            notice_period: "1".to_string(),
            notice_unit: "months".to_string(),
            auto_renew: "12".to_string(),
            contract_number: String::new(),
            customer_number: String::new(),
            show_promo: false,
            promo_amount: String::new(),
            promo_date: String::new(),
            is_dirty: false,
        }
    }
}

#[component]
pub fn NewContractForm(
    mut draft: Signal<NewContractDraft>,
    categories: Vec<Category>,
    preview_deadline_label: String,
    error: Option<String>,
    on_submit: EventHandler<FormEvent>,
    is_modal: bool,
) -> Element {
    rsx! {
        form {
            id: "new-contract-form",
            class: if is_modal { "NewContractForm NewContractForm--modal" } else { "NewContractForm" },
            onsubmit: move |event| on_submit.call(event),
            div { class: "NewContractForm__field",
                label { r#for: "new-contract-provider", "Anbieter / Vertrag *" }
                Input {
                    id: "new-contract-provider",
                    r#type: "text",
                    placeholder: "z. B. Vodafone CableMax",
                    required: true,
                    value: draft().provider,
                    on_value_change: move |value| {
                        draft.with_mut(|draft| {
                            draft.provider = value;
                            draft.is_dirty = true;
                        });
                    }
                }
            }
            div { class: "NewContractForm__fieldRow",
                div { class: "NewContractForm__field",
                    label { r#for: "new-contract-category", "Kategorie *" }
                    Select {
                        id: "new-contract-category",
                        required: true,
                        value: draft().category_id,
                        on_value_change: move |value| {
                            draft.with_mut(|draft| {
                                draft.category_id = value;
                                draft.is_dirty = true;
                            });
                        },
                        options: categories.iter().map(|category| {
                            SelectOption::new(&category.id, format!("{} {}", category.icon, category.name))
                        }).collect(),
                    }
                }
                div { class: "NewContractForm__field",
                    label { r#for: "new-contract-status", "Status" }
                    Select {
                        id: "new-contract-status",
                        value: draft().status,
                        on_value_change: move |value| {
                            draft.with_mut(|draft| {
                                draft.status = value;
                                draft.is_dirty = true;
                            });
                        },
                        options: ContractStatus::ALL.into_iter().map(|status| {
                            SelectOption::new(status.value(), status.label())
                        }).collect(),
                    }
                }
            }
            div { class: "NewContractForm__fieldRow",
                div { class: "NewContractForm__field",
                    label { r#for: "new-contract-amount", "Betrag (€) *" }
                    Input {
                        id: "new-contract-amount",
                        r#type: "text",
                        inputmode: "decimal",
                        placeholder: "19,99",
                        required: true,
                        value: draft().amount,
                        on_value_change: move |value| {
                            draft.with_mut(|draft| {
                                draft.amount = value;
                                draft.is_dirty = true;
                            });
                        }
                    }
                }
                div { class: "NewContractForm__field",
                    label { r#for: "new-contract-billing-cycle", "Zahlungsintervall" }
                    Select {
                        id: "new-contract-billing-cycle",
                        value: draft().billing_cycle,
                        on_value_change: move |value| {
                            draft.with_mut(|draft| {
                                draft.billing_cycle = value;
                                draft.is_dirty = true;
                            });
                        },
                        options: vec![
                            SelectOption::new("monthly", "Monatlich"),
                            SelectOption::new("quarterly", "Vierteljährlich"),
                            SelectOption::new("semi_annual", "Halbjährlich"),
                            SelectOption::new("yearly", "Jährlich"),
                        ],
                    }
                }
            }
            div { class: "NewContractForm__fieldRow",
                div { class: "NewContractForm__field",
                    label { r#for: "new-contract-start-date", "Vertragsbeginn *" }
                    Input {
                        id: "new-contract-start-date",
                        r#type: "date",
                        required: true,
                        value: draft().start_date,
                        on_value_change: move |value| {
                            draft.with_mut(|draft| {
                                draft.start_date = value;
                                draft.is_dirty = true;
                            });
                        }
                    }
                }
                div { class: "NewContractForm__field",
                    label { r#for: "new-contract-min-term", "Mindestlaufzeit (Mon.)" }
                    Input {
                        id: "new-contract-min-term",
                        r#type: "number",
                        min: "1",
                        max: "60",
                        required: true,
                        value: draft().minimum_term,
                        on_value_change: move |value| {
                            draft.with_mut(|draft| {
                                draft.minimum_term = value;
                                draft.is_dirty = true;
                            });
                        }
                    }
                }
            }
            div { class: "NewContractForm__fieldRow",
                div { class: "NewContractForm__field",
                    label { r#for: "new-contract-notice-period", "Kündigungsfrist" }
                    div { class: "NewContractForm__fieldPair",
                        Input {
                            id: "new-contract-notice-period",
                            r#type: "number",
                            min: "0",
                            max: "365",
                            required: true,
                            value: draft().notice_period,
                            on_value_change: move |value| {
                                draft.with_mut(|draft| {
                                    draft.notice_period = value;
                                    draft.is_dirty = true;
                                });
                            }
                        }
                        Select {
                            aria_label: "Einheit der Kündigungsfrist",
                            value: draft().notice_unit,
                            on_value_change: move |value| {
                                draft.with_mut(|draft| {
                                    draft.notice_unit = value;
                                    draft.is_dirty = true;
                                });
                            },
                            options: vec![
                                SelectOption::new("months", "Monate"),
                                SelectOption::new("days", "Tage"),
                            ],
                        }
                    }
                }
                div { class: "NewContractForm__field",
                    label { r#for: "new-contract-auto-renew", "Verlängerung (Mon.)" }
                    Input {
                        id: "new-contract-auto-renew",
                        r#type: "number",
                        min: "1",
                        max: "24",
                        required: true,
                        value: draft().auto_renew,
                        on_value_change: move |value| {
                            draft.with_mut(|draft| {
                                draft.auto_renew = value;
                                draft.is_dirty = true;
                            });
                        }
                    }
                }
            }
            div { class: "NewContractForm__deadlinePreview",
                span { "Spätester Kündigungstermin:" }
                strong { "{preview_deadline_label}" }
            }
            Disclosure {
                label: "Abweichender Preis nach Aktionszeitraum",
                expanded: draft().show_promo,
                on_toggle: move |expanded| {
                    draft.with_mut(|draft| {
                        draft.show_promo = expanded;
                        draft.is_dirty = true;
                    });
                },
                div { class: "NewContractForm__fieldRow",
                    div { class: "NewContractForm__field",
                        label { r#for: "new-contract-promo-amount", "Folgepreis (€)" }
                        Input {
                            id: "new-contract-promo-amount",
                            r#type: "text",
                            inputmode: "decimal",
                            placeholder: "44,99",
                            required: true,
                            value: draft().promo_amount,
                            on_value_change: move |value| {
                                draft.with_mut(|draft| {
                                    draft.promo_amount = value;
                                    draft.is_dirty = true;
                                });
                            }
                        }
                    }
                    div { class: "NewContractForm__field",
                        label { r#for: "new-contract-promo-date", "Gültig ab Datum" }
                        Input {
                            id: "new-contract-promo-date",
                            r#type: "date",
                            required: true,
                            value: draft().promo_date,
                            on_value_change: move |value| {
                                draft.with_mut(|draft| {
                                    draft.promo_date = value;
                                    draft.is_dirty = true;
                                });
                            }
                        }
                    }
                }
            }
            div { class: "NewContractForm__field",
                span { class: "NewContractForm__fieldLabel", "Vertrags- & Kundennummer (optional)" }
                div { class: "NewContractForm__fieldRow",
                    Input {
                        r#type: "text",
                        placeholder: "Vertragsnummer",
                        aria_label: "Vertragsnummer",
                        value: draft().contract_number,
                        on_value_change: move |value| {
                            draft.with_mut(|draft| {
                                draft.contract_number = value;
                                draft.is_dirty = true;
                            });
                        }
                    }
                    Input {
                        r#type: "text",
                        placeholder: "Kundennummer",
                        aria_label: "Kundennummer",
                        value: draft().customer_number,
                        on_value_change: move |value| {
                            draft.with_mut(|draft| {
                                draft.customer_number = value;
                                draft.is_dirty = true;
                            });
                        }
                    }
                }
            }
            if let Some(message) = error {
                p { class: "NewContractForm__error", role: "alert", "{message}" }
            }
            if !is_modal {
                div { class: "NewContractForm__actions",
                    ButtonLink { to: Route::Contracts {}, variant: ButtonVariant::Soft, "Abbrechen" }
                    Button { variant: ButtonVariant::Primary, submit: true, "Vertrag speichern" }
                }
            }
        }
    }
}
