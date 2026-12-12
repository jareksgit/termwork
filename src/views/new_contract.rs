use dioxus::prelude::*;

use crate::{
    components::{
        app::DialogState,
        base::{ButtonLink, ButtonVariant},
        NewContractDraft, NewContractForm, PageHeading,
    },
    domain::{
        cancellation_deadline, categories, date_before, format_date, BillingCycle, BillingTerm,
        CancellationRule, Contract, ContractStatus, NoticeUnit, ReminderChannel, ReminderRule,
    },
    Route,
};

#[component]
pub fn NewContractPage() -> Element {
    let mut contracts = use_context::<Signal<Vec<Contract>>>();
    let active_route = use_route::<Route>();
    let is_modal = !matches!(&active_route, Route::NewContract {});
    let mut new_contract_modal_state = use_context::<Signal<DialogState>>();
    let mut new_contract_draft = use_context::<Signal<NewContractDraft>>();
    let form_draft = new_contract_draft();
    let mut error = use_signal(|| None::<String>);
    let mut created = use_signal(|| false);
    let categories = categories();
    let preview_deadline = form_draft
        .minimum_term
        .parse::<u16>()
        .ok()
        .zip(form_draft.notice_period.parse::<u16>().ok())
        .and_then(|(term, notice)| {
            let unit = if form_draft.notice_unit == "days" {
                NoticeUnit::Days
            } else {
                NoticeUnit::Months
            };
            cancellation_deadline(&form_draft.start_date, term, notice, unit)
        });
    let preview_deadline_label = preview_deadline
        .as_deref()
        .map(|date| format_date(date))
        .as_deref()
        .unwrap_or("Wird nach Eingabe berechnet")
        .to_string();

    let save_contract = move |event: FormEvent| {
        event.prevent_default();
        let draft = new_contract_draft();
        let provider_name = draft.provider.trim().to_string();
        let amount_cents = parse_amount_cents(&draft.amount);
        let contract_start_date = draft.start_date.clone();
        let minimum_term_months = draft
            .minimum_term
            .parse::<u16>()
            .ok()
            .filter(|value| *value > 0);
        let notice_period_value = draft.notice_period.parse::<u16>().ok();
        let auto_renew_months = draft
            .auto_renew
            .parse::<u16>()
            .ok()
            .filter(|value| *value > 0);

        let Some(amount_cents) = amount_cents else {
            error.set(Some(
                "Bitte Anbieter und einen gültigen Preis eintragen.".to_string(),
            ));
            return;
        };
        let Some(minimum_term_months) = minimum_term_months else {
            error.set(Some(
                "Bitte eine gültige Mindestlaufzeit eintragen.".to_string(),
            ));
            return;
        };
        let Some(notice_period_value) = notice_period_value else {
            error.set(Some(
                "Bitte eine gültige Kündigungsfrist eintragen.".to_string(),
            ));
            return;
        };
        let Some(auto_renew_months) = auto_renew_months else {
            error.set(Some(
                "Bitte eine gültige Verlängerungsdauer eintragen.".to_string(),
            ));
            return;
        };
        if provider_name.is_empty() || contract_start_date.is_empty() {
            error.set(Some(
                "Bitte alle Pflichtfelder korrekt ausfüllen.".to_string(),
            ));
            return;
        }

        let promo_term = if draft.show_promo {
            let Some(promo_price_cents) = parse_amount_cents(&draft.promo_amount) else {
                error.set(Some(
                    "Bitte einen gültigen Folgepreis für den Aktionszeitraum eintragen."
                        .to_string(),
                ));
                return;
            };
            let promo_start_date = draft.promo_date.clone();
            if promo_start_date <= contract_start_date {
                error.set(Some(
                    "Das Folgepreis-Datum muss nach dem Vertragsbeginn liegen.".to_string(),
                ));
                return;
            }
            let Some(initial_term_end) = date_before(&promo_start_date) else {
                error.set(Some(
                    "Bitte ein gültiges Datum für den Folgepreis eintragen.".to_string(),
                ));
                return;
            };
            Some((promo_price_cents, promo_start_date, initial_term_end))
        } else {
            None
        };

        let mut store = contracts.write();
        let id = format!("contract-{}", store.len() + 1);
        let contract_id = id.clone();
        let cycle = match draft.billing_cycle.as_str() {
            "quarterly" => BillingCycle::Quarterly,
            "semi_annual" => BillingCycle::SemiAnnual,
            "yearly" => BillingCycle::Yearly,
            _ => BillingCycle::Monthly,
        };
        let period_unit = if draft.notice_unit == "days" {
            NoticeUnit::Days
        } else {
            NoticeUnit::Months
        };
        let contract_status =
            ContractStatus::from_value(&draft.status).unwrap_or(ContractStatus::Active);
        let billing_terms =
            if let Some((promo_price_cents, promo_start_date, initial_term_end)) = promo_term {
                vec![
                    BillingTerm {
                        id: format!("{contract_id}-billing-1"),
                        contract_id: contract_id.clone(),
                        amount_cents,
                        currency: "EUR".to_string(),
                        billing_cycle: cycle,
                        valid_from: contract_start_date.clone(),
                        valid_to: Some(initial_term_end),
                        change_reason: Some("Aktionspreis".to_string()),
                        next_billing_date: None,
                        payment_method: None,
                    },
                    BillingTerm {
                        id: format!("{contract_id}-billing-2"),
                        contract_id: contract_id.clone(),
                        amount_cents: promo_price_cents,
                        currency: "EUR".to_string(),
                        billing_cycle: cycle,
                        valid_from: promo_start_date,
                        valid_to: None,
                        change_reason: Some("Regulärpreis nach Aktionsende".to_string()),
                        next_billing_date: None,
                        payment_method: None,
                    },
                ]
            } else {
                vec![BillingTerm {
                    id: format!("{contract_id}-billing-1"),
                    contract_id: contract_id.clone(),
                    amount_cents,
                    currency: "EUR".to_string(),
                    billing_cycle: cycle,
                    valid_from: contract_start_date.clone(),
                    valid_to: None,
                    change_reason: Some("Starttarif".to_string()),
                    next_billing_date: None,
                    payment_method: None,
                }]
            };
        store.push(Contract {
            id,
            provider_name,
            category_id: draft.category_id.clone(),
            status: contract_status,
            contract_number: if draft.contract_number.trim().is_empty() {
                None
            } else {
                Some(draft.contract_number.trim().to_string())
            },
            customer_number: if draft.customer_number.trim().is_empty() {
                None
            } else {
                Some(draft.customer_number.trim().to_string())
            },
            cancellation_url_or_email: None,
            notes: None,
            billing_terms,
            cancellation_rule: CancellationRule {
                contract_id: contract_id.clone(),
                start_date: contract_start_date.clone(),
                minimum_term_months,
                notice_period_value,
                notice_period_unit: period_unit,
                notice_reference: "zum Ende der Mindestlaufzeit".to_string(),
                auto_renew_months,
                cancellation_deadline_cached: cancellation_deadline(
                    &contract_start_date,
                    minimum_term_months,
                    notice_period_value,
                    period_unit,
                ),
            },
            reminder_rules: [30, 14, 3]
                .into_iter()
                .map(|days| ReminderRule {
                    id: format!("{contract_id}-reminder-{days}"),
                    contract_id: contract_id.clone(),
                    days_before_deadline: days,
                    channel: ReminderChannel::InApp,
                    is_enabled: true,
                    last_triggered_at: None,
                })
                .collect(),
            documents: Vec::new(),
        });
        error.set(None);
        new_contract_draft.set(NewContractDraft::default());
        if is_modal {
            new_contract_modal_state.set(DialogState::Closing);
        } else {
            created.set(true);
        }
    };

    rsx! {
        div { class: "NewContractPage",
            if !is_modal {
                PageHeading {
                    title: "Vertrag hinzufügen".to_string(),
                    subtitle: "Lege die wichtigsten Vertragsdaten an.".to_string()
                }
            }
            if created() {
                div { class: "NewContractPage__success",
                    span { class: "NewContractPage__successIcon", "✓" }
                    strong { "Vertrag gespeichert" }
                    span { "Der Vertrag wurde deiner Übersicht hinzugefügt." }
                    ButtonLink {
                        to: Route::Contracts {},
                        variant: ButtonVariant::Primary,
                        "Zur Vertragsübersicht"
                    }
                }
            } else {
                NewContractForm {
                    draft: new_contract_draft,
                    categories,
                    preview_deadline_label,
                    error: error(),
                    on_submit: save_contract,
                    is_modal,
                }
            }

        }
    }
}

fn parse_amount_cents(value: &str) -> Option<u64> {
    value
        .trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite() && *value > 0.0)
        .map(|value| (value * 100.0).round() as u64)
}
