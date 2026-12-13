use dioxus::prelude::*;

use crate::{
    app::Route,
    components::{Button, ButtonVariant, Dialog, ViewHeading},
    domain::Contract,
};

use super::{
    super::components::{
        FormBasics, FormBillingSchedules, FormDetails, FormReminderRules, FormTermDeadlines,
    },
    form::{ContractDraft, ContractFormFooter, ContractFormId, ContractStep},
};

const TITLE_ID: &str = "contract-edit-title";

#[component]
pub(crate) fn ContractEditView(id: Option<String>) -> Element {
    let store = use_context::<Signal<Vec<Contract>>>();
    let contract = id.as_ref().and_then(|id| {
        store
            .read()
            .iter()
            .find(|contract| &contract.id == id)
            .cloned()
    });
    let mut new_contract_draft = use_context::<Signal<ContractDraft>>();
    let mut is_draft_toast_visible = use_context::<Signal<bool>>();
    let existing_draft = use_signal(|| {
        contract
            .as_ref()
            .map(ContractDraft::from)
            .unwrap_or_default()
    });
    let step = use_signal(ContractStep::default);
    let mut closing = use_signal(|| false);
    let nav = use_navigator();

    let is_new = id.is_none();
    let (form_id, draft) = if is_new {
        (ContractFormId::New, new_contract_draft)
    } else {
        (ContractFormId::Edit, existing_draft)
    };
    let (title, subtitle) = match &contract {
        Some(contract) => (
            "Vertrag bearbeiten",
            Some(contract.basics.provider_name.clone()),
        ),
        None if is_new => (
            "Vertrag hinzufügen",
            Some("Zum Speichern reichen Anbieter und Kategorie.".to_string()),
        ),
        None => ("Vertrag nicht gefunden", None),
    };
    let has_form = is_new || contract.is_some();
    let return_to = contract
        .map(|contract| Route::ContractDetail { id: contract.id })
        .unwrap_or(Route::Contracts {});

    use_effect(move || {
        if is_new {
            is_draft_toast_visible.set(false);
        }
    });

    rsx! {
        Dialog {
            title_id: TITLE_ID,
            is_closing: closing(),
            on_dismiss: move |_| closing.set(true),
            on_close_animation_end: move |_| {
                if closing() {
                    if is_new && new_contract_draft.read().is_dirty() {
                        is_draft_toast_visible.set(true);
                    }
                    nav.replace(return_to.clone());
                }
            },
            header: rsx! {
                ViewHeading { title_id: TITLE_ID, title, subtitle }
            },
            content: rsx! {
                if has_form {
                    ContractForm {
                        form_id,
                        draft,
                        step,
                        contract_id: id,
                        on_saved: move |_| {
                            if is_new {
                                new_contract_draft.set(ContractDraft::default());
                            }
                            closing.set(true);
                        },
                    }
                } else {
                    p { "Dieser Vertrag ist nicht mehr verfügbar." }
                }
            },
            footer: rsx! {
                if has_form {
                    ContractFormFooter {
                        form_id,
                        draft,
                        step,
                        on_cancel: move |_| closing.set(true),
                    }
                } else {
                    div { class: "Dialog__actions",
                        Button {
                            variant: ButtonVariant::Soft,
                            onclick: move |_| closing.set(true),
                            "Schließen"
                        }
                    }
                }
            },
        }
    }
}

#[component]
fn ContractForm(
    form_id: ContractFormId,
    draft: Signal<ContractDraft>,
    mut step: Signal<ContractStep>,
    contract_id: Option<String>,
    on_saved: EventHandler<()>,
) -> Element {
    let mut store = use_context::<Signal<Vec<Contract>>>();
    let mut error = use_signal(|| None::<(ContractStep, &'static str)>);
    let mut saved = use_signal(|| false);
    let current_step = step();
    let index = current_step as usize;
    use_context_provider(|| form_id);

    use_effect(move || {
        let _ = step();
        document::eval(&format!(
            "document.querySelector('#{} .CreateContract__step')?.scrollIntoView({{block: 'nearest'}});",
            form_id.form(),
        ));
    });

    rsx! {
        form {
            id: form_id.form(),
            class: "CreateContract",
            novalidate: true,
            onsubmit: move |event| {
                event.prevent_default();
                if saved() {
                    return;
                }
                let mut contracts = store.write();
                let id = contract_id.clone().unwrap_or_else(|| {
                    (contracts.len() + 1..)
                        .map(|number| format!("contract-{number}"))
                        .find(|id| contracts.iter().all(|contract| contract.id != *id))
                        .expect("A new contract ID is available")
                });

                let contract = match draft.read().build(id.clone()) {
                    Ok(contract) => contract,
                    Err((invalid_step, message)) => {
                        step.set(invalid_step);
                        error.set(Some((invalid_step, message)));
                        return;
                    }
                };

                if contract_id.is_some() {
                    let Some(existing) = contracts.iter_mut().find(|existing| existing.id == id) else {
                        error.set(Some((step(), "Dieser Vertrag ist nicht mehr verfügbar.")));
                        return;
                    };
                    *existing = contract;
                } else {
                    contracts.push(contract);
                }

                drop(contracts);
                saved.set(true);
                on_saved.call(());
            },
            div { class: "CreateContract__step", aria_live: "polite",
                p { "Schritt {index + 1} von {ContractStep::ALL.len()}" }
                h2 { "{current_step.label()}" }
            }
            match current_step {
                ContractStep::Basics => rsx! { FormBasics { draft } },
                ContractStep::TermDeadlines => rsx! { FormTermDeadlines { draft } },
                ContractStep::BillingSchedules => rsx! { FormBillingSchedules { draft } },
                ContractStep::Details => rsx! { FormDetails { draft } },
                ContractStep::ReminderRules => rsx! { FormReminderRules { draft } },
            }
            if let Some((error_step, message)) = error() {
                if error_step == current_step {
                    p { class: "CreateContract__error", role: "alert", "{message}" }
                }
            }
        }
    }
}
