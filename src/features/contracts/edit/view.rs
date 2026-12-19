use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::Route,
    components::{Button, ButtonVariant, Dialog, ViewHeading},
    features::contracts::store::{ContractStore, SaveContractError},
};

use super::{
    super::components::{
        ContractFormSteps, FormBasics, FormBillingSchedules, FormDetails, FormTermDeadlines,
    },
    form::{ContractDraft, ContractFormActions, ContractFormId, ContractStep},
};

const TITLE_ID: &str = "contract-edit-title";

#[component]
pub(crate) fn ContractEditView(id: String, section: Option<String>) -> Element {
    let store = use_context::<ContractStore>();
    let contract = store.find(&id);
    let draft = use_signal(|| {
        contract
            .as_ref()
            .map(ContractDraft::from)
            .unwrap_or_default()
    });
    let step = use_signal(|| {
        section
            .as_deref()
            .and_then(ContractStep::from_query)
            .unwrap_or_default()
    });
    let mut closing = use_signal(|| false);
    let nav = use_navigator();

    let form_id = ContractFormId::Edit;
    let (title, subtitle) = match &contract {
        Some(contract) => (
            t!("edit-contract"),
            Some(contract.basics.provider_name.clone()),
        ),
        None => (t!("contract-not-found"), None),
    };
    let has_form = contract.is_some();
    let return_to = contract
        .map(|contract| Route::ContractDetail { id: contract.id })
        .unwrap_or(Route::Contracts {});

    rsx! {
        Dialog {
            title_id: TITLE_ID,
            is_closing: closing(),
            on_dismiss: move |_| closing.set(true),
            on_close_animation_end: move |_| {
                if closing() {
                    nav.replace(return_to.clone());
                }
            },
            header: rsx! {
                ViewHeading {
                    title_id: TITLE_ID,
                    title,
                    subtitle,
                    action: has_form.then(|| rsx! {
                        Button {
                            variant: ButtonVariant::Primary,
                            submit: true,
                            form: form_id.form(),
                            {t!("save")}
                        }
                    }),
                }
                if has_form {
                    ContractFormSteps { step: step() }
                }
            },
            content: rsx! {
                if has_form {
                    ContractForm {
                        form_id,
                        draft,
                        step,
                        contract_id: id,
                        on_cancel: move |_| closing.set(true),
                        on_saved: move |_| closing.set(true),
                    }
                } else {
                    p { {t!("contract-unavailable")} }
                    div { class: "Dialog__actions Dialog__actions--end",
                        Button {
                            variant: ButtonVariant::Soft,
                            onclick: move |_| closing.set(true),
                            {t!("close")}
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
    contract_id: String,
    on_cancel: EventHandler<()>,
    on_saved: EventHandler<()>,
) -> Element {
    let store = use_context::<ContractStore>();
    let mut error = use_signal(|| None::<(ContractStep, &'static str)>);
    let mut saved = use_signal(|| false);
    let current_step = step();
    use_context_provider(|| form_id);

    use_effect(move || {
        let current_step = step();
        let target = if error().is_some_and(|(error_step, _)| error_step == current_step) {
            " .CreateContract__error"
        } else {
            ""
        };
        document::eval(&format!(
            "document.querySelector('#{}{target}')?.scrollIntoView({{block: 'start'}});",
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
                let result = {
                    let draft = draft.read();
                    store.save(Some(&contract_id), draft.payment_method(), |id| draft.build(id, store.today()))
                };
                match result {
                    Ok(()) => {}
                    Err(SaveContractError::Invalid((invalid_step, message))) => {
                        step.set(invalid_step);
                        error.set(Some((invalid_step, message)));
                        return;
                    }
                    Err(SaveContractError::Missing) => {
                        error.set(Some((step(), "contract-unavailable")));
                        return;
                    }
                }
                saved.set(true);
                on_saved.call(());
            },
            if let Some((error_step, message)) = error() {
                if error_step == current_step {
                    p { class: "CreateContract__error", role: "alert", {t!(message)} }
                }
            }
            match current_step {
                ContractStep::Basics => rsx! { FormBasics { draft } },
                ContractStep::TermDeadlines => rsx! { FormTermDeadlines { draft } },
                ContractStep::BillingSchedules => rsx! { FormBillingSchedules { draft } },
                ContractStep::Details => rsx! { FormDetails { draft } },
            }
            ContractFormActions { step, on_cancel }
        }
    }
}
