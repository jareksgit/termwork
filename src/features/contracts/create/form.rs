use dioxus::prelude::*;

use crate::{
    app::Route,
    components::{Button, ButtonLink, ButtonVariant},
    domain::{
        cancellation_deadline, category_for, date_before, is_valid_date, BillingCycle, BillingTerm,
        CancellationRule, Contract, ContractStatus, NoticeUnit, ReminderChannel, ReminderRule,
    },
};

use super::steps::{Basics, Costs, Deadlines, Other};

const CREATE_CONTRACT_FORM_ID: &str = "new-contract-form";

#[derive(Clone, PartialEq)]
pub(crate) struct CreateContractDraft {
    pub(super) provider_name: String,
    pub(super) category_id: String,
    pub(super) status: String,
    pub(super) start_date: String,
    pub(super) minimum_term: String,
    pub(super) notice_period: String,
    pub(super) notice_unit: String,
    pub(super) auto_renew: String,
    pub(super) amount: String,
    pub(super) billing_cycle: String,
    pub(super) show_promo: bool,
    pub(super) promo_amount: String,
    pub(super) promo_date: String,
    pub(super) contract_number: String,
    pub(super) customer_number: String,
    pub(super) cancellation_contact: String,
    pub(super) notes: String,
}

impl Default for CreateContractDraft {
    fn default() -> Self {
        Self {
            provider_name: String::new(),
            category_id: String::new(),
            status: ContractStatus::Active.value().to_string(),
            start_date: String::new(),
            minimum_term: String::new(),
            notice_period: String::new(),
            notice_unit: "months".to_string(),
            auto_renew: String::new(),
            amount: String::new(),
            billing_cycle: "monthly".to_string(),
            show_promo: false,
            promo_amount: String::new(),
            promo_date: String::new(),
            contract_number: String::new(),
            customer_number: String::new(),
            cancellation_contact: String::new(),
            notes: String::new(),
        }
    }
}

impl CreateContractDraft {
    pub(crate) fn is_dirty(&self) -> bool {
        self != &Self::default()
    }

    fn notice_unit(&self) -> NoticeUnit {
        if self.notice_unit == "days" {
            NoticeUnit::Days
        } else {
            NoticeUnit::Months
        }
    }

    pub(super) fn deadline(&self) -> Option<String> {
        cancellation_deadline(
            &self.start_date,
            self.minimum_term.parse().ok()?,
            self.notice_period.parse().ok()?,
            self.notice_unit(),
        )
    }

    fn build(&self, id: String) -> Result<Contract, (CreateContractStep, &'static str)> {
        let provider_name = optional_text(&self.provider_name).ok_or((
            CreateContractStep::Basics,
            "Bitte gib einen Anbieter oder Vertragsnamen ein.",
        ))?;
        let category = category_for(&self.category_id).ok_or((
            CreateContractStep::Basics,
            "Bitte wähle eine Kategorie aus.",
        ))?;
        let start_date = optional_text(&self.start_date);
        if start_date
            .as_deref()
            .is_some_and(|date| !is_valid_date(date))
        {
            return Err((
                CreateContractStep::Deadlines,
                "Bitte gib einen gültigen Vertragsbeginn ein.",
            ));
        }

        let minimum_term_months = optional_number(&self.minimum_term, 1..=60).map_err(|()| {
            (
                CreateContractStep::Deadlines,
                "Die Mindestlaufzeit muss zwischen 1 und 60 Monaten liegen.",
            )
        })?;
        let notice_period_value = optional_number(&self.notice_period, 0..=365).map_err(|()| {
            (
                CreateContractStep::Deadlines,
                "Die Kündigungsfrist muss zwischen 0 und 365 liegen.",
            )
        })?;
        let auto_renew_months = optional_number(&self.auto_renew, 1..=24).map_err(|()| {
            (
                CreateContractStep::Deadlines,
                "Die Verlängerung muss zwischen 1 und 24 Monaten liegen.",
            )
        })?;
        let deadline = self.deadline();
        let billing_terms = self
            .billing_terms(&id, start_date.as_deref())
            .map_err(|message| (CreateContractStep::Costs, message))?;
        let reminder_rules = if deadline.is_some() {
            [30, 14, 3]
                .into_iter()
                .map(|days| ReminderRule {
                    id: format!("{id}-reminder-{days}"),
                    contract_id: id.clone(),
                    days_before_deadline: days,
                    channel: ReminderChannel::InApp,
                    is_enabled: true,
                    last_triggered_at: None,
                })
                .collect()
        } else {
            Vec::new()
        };

        Ok(Contract {
            category,
            provider_name,
            status: ContractStatus::from_value(&self.status).unwrap_or(ContractStatus::Active),
            contract_number: optional_text(&self.contract_number),
            customer_number: optional_text(&self.customer_number),
            cancellation_url_or_email: optional_text(&self.cancellation_contact),
            notes: (!self.notes.trim().is_empty()).then(|| self.notes.clone()),
            billing_terms,
            cancellation_rule: CancellationRule {
                contract_id: id.clone(),
                start_date,
                minimum_term_months,
                notice_period_value,
                notice_period_unit: self.notice_unit(),
                notice_reference: "zum Ende der Mindestlaufzeit".to_string(),
                auto_renew_months,
                cancellation_deadline_cached: deadline,
            },
            reminder_rules,
            documents: Vec::new(),
            id,
        })
    }

    fn billing_terms(
        &self,
        id: &str,
        start_date: Option<&str>,
    ) -> Result<Vec<BillingTerm>, &'static str> {
        let follow_up = !self.promo_amount.trim().is_empty() || !self.promo_date.is_empty();
        if self.amount.trim().is_empty() && !follow_up {
            return Ok(Vec::new());
        }

        let amount =
            parse_amount_cents(&self.amount).ok_or("Bitte gib einen gültigen Betrag ein.")?;
        let cycle = match self.billing_cycle.as_str() {
            "quarterly" => BillingCycle::Quarterly,
            "semi_annual" => BillingCycle::SemiAnnual,
            "yearly" => BillingCycle::Yearly,
            _ => BillingCycle::Monthly,
        };
        let term =
            |index, amount_cents, valid_from: Option<&str>, valid_to, reason: &str| BillingTerm {
                id: format!("{id}-billing-{index}"),
                contract_id: id.to_string(),
                amount_cents,
                currency: "EUR".to_string(),
                billing_cycle: cycle,
                valid_from: valid_from.map(str::to_string),
                valid_to,
                change_reason: Some(reason.to_string()),
                next_billing_date: None,
                payment_method: None,
            };

        if !follow_up {
            return Ok(vec![term(1, amount, start_date, None, "Starttarif")]);
        }

        let next_amount = parse_amount_cents(&self.promo_amount)
            .ok_or("Bitte gib einen gültigen Folgepreis ein.")?;
        let initial_end = date_before(&self.promo_date)
            .ok_or("Bitte gib ein gültiges Datum für den Folgepreis ein.")?;
        if start_date.is_some_and(|start| self.promo_date.as_str() <= start) {
            return Err("Der Folgepreis muss nach Vertragsbeginn gelten.");
        }

        Ok(vec![
            term(1, amount, start_date, Some(initial_end), "Aktionspreis"),
            term(
                2,
                next_amount,
                Some(&self.promo_date),
                None,
                "Regulärpreis nach Aktionsende",
            ),
        ])
    }
}

fn optional_text(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

fn optional_number(value: &str, range: std::ops::RangeInclusive<u16>) -> Result<Option<u16>, ()> {
    if value.is_empty() {
        return Ok(None);
    }
    value
        .parse()
        .ok()
        .filter(|number| range.contains(number))
        .map(Some)
        .ok_or(())
}

fn parse_amount_cents(value: &str) -> Option<u64> {
    let cents = (value.trim().replace(',', ".").parse::<f64>().ok()? * 100.0).round();
    (cents >= 1.0 && cents < u64::MAX as f64).then_some(cents as u64)
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) enum CreateContractStep {
    #[default]
    Basics,
    Deadlines,
    Costs,
    Other,
}

impl CreateContractStep {
    const ALL: [Self; 4] = [Self::Basics, Self::Deadlines, Self::Costs, Self::Other];

    fn previous(self) -> Option<Self> {
        (self as usize).checked_sub(1).map(|index| Self::ALL[index])
    }

    fn next(self) -> Option<Self> {
        Self::ALL.get(self as usize + 1).copied()
    }

    fn label(self) -> &'static str {
        match self {
            Self::Basics => "Stammdaten",
            Self::Deadlines => "Laufzeit & Kündigung",
            Self::Costs => "Kosten",
            Self::Other => "Sonstiges",
        }
    }
}

#[component]
pub(crate) fn CreateContractFooter(
    mut step: Signal<CreateContractStep>,
    on_cancel: EventHandler<()>,
) -> Element {
    let current_step = step();

    rsx! {
        div { class: "CreateContract__footer",
            if let Some(previous) = current_step.previous() {
                Button {
                    variant: ButtonVariant::Soft,
                    onclick: move |_| step.set(previous),
                    "Zurück"
                }
            } else {
                Button {
                    variant: ButtonVariant::Soft,
                    onclick: move |_| on_cancel.call(()),
                    "Abbrechen"
                }
            }
            div { class: "CreateContract__footerActions",
                if let Some(next) = current_step.next() {
                    Button {
                        variant: ButtonVariant::Soft,
                        onclick: move |_| step.set(next),
                        "Weiter"
                    }
                }
                Button {
                    variant: ButtonVariant::Primary,
                    submit: true,
                    form: CREATE_CONTRACT_FORM_ID,
                    "Vertrag speichern"
                }
            }
        }
    }
}

#[component]
pub(crate) fn CreateContract(
    mut draft: Signal<CreateContractDraft>,
    mut step: Signal<CreateContractStep>,
    is_modal: bool,
    on_saved: EventHandler<()>,
) -> Element {
    let mut store = use_context::<Signal<Vec<Contract>>>();
    let mut error = use_signal(|| None::<(CreateContractStep, &'static str)>);
    let mut saved = use_signal(|| false);
    let current_step = step();
    let index = current_step as usize;

    rsx! {
        form {
            id: CREATE_CONTRACT_FORM_ID,
            class: if is_modal { "CreateContract CreateContract--modal" } else { "CreateContract" },
            onsubmit: move |event| {
                event.prevent_default();
                if saved() {
                    return;
                }
                let mut contracts = store.write();
                let id = (contracts.len() + 1..)
                    .map(|number| format!("contract-{number}"))
                    .find(|id| contracts.iter().all(|contract| contract.id != *id))
                    .expect("A new contract ID is available");
                let contract = draft.read().build(id);
                match contract {
                    Ok(contract) => contracts.push(contract),
                    Err((invalid_step, message)) => {
                        if invalid_step == CreateContractStep::Costs {
                            let mut draft = draft.write();
                            if !draft.promo_amount.is_empty() || !draft.promo_date.is_empty() {
                                draft.show_promo = true;
                            }
                        }
                        step.set(invalid_step);
                        error.set(Some((invalid_step, message)));
                        return;
                    }
                }
                drop(contracts);
                saved.set(true);
                draft.set(CreateContractDraft::default());
                on_saved.call(());
            },
            div { class: "CreateContract__step", aria_live: "polite",
                p { "Schritt {index + 1} von {CreateContractStep::ALL.len()}" }
                h2 { "{current_step.label()}" }
            }
            match current_step {
                CreateContractStep::Basics => rsx! { Basics { draft } },
                CreateContractStep::Deadlines => rsx! { Deadlines { draft } },
                CreateContractStep::Costs => rsx! { Costs { draft } },
                CreateContractStep::Other => rsx! { Other { draft } },
            }
            if let Some((error_step, message)) = error() {
                if error_step == current_step {
                    p { class: "CreateContract__error", role: "alert", "{message}" }
                }
            }
            if !is_modal {
                div { class: "CreateContract__navigation",
                    if let Some(previous) = current_step.previous() {
                        Button {
                            variant: ButtonVariant::Soft,
                            onclick: move |_| step.set(previous),
                            "Zurück"
                        }
                    }
                    if let Some(next) = current_step.next() {
                        Button {
                            variant: ButtonVariant::Soft,
                            onclick: move |_| step.set(next),
                            "Weiter"
                        }
                    }
                }
                div { class: "CreateContract__actions",
                    ButtonLink { to: Route::Contracts {}, variant: ButtonVariant::Soft, "Abbrechen" }
                    Button { variant: ButtonVariant::Primary, submit: true, "Vertrag speichern" }
                }
            }
        }
    }
}
