use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::Route,
    components::{Button, ButtonVariant, Dialog, ViewHeading},
    features::contracts::store::{ContractStore, SaveContractError},
};

use super::{
    super::components::{
        ContractFormSteps, FormBasics, FormBillingSchedules, FormDetails, FormReminderRules,
        FormTermDeadlines,
    },
    form::{ContractDraft, ContractFormActions, ContractFormId, ContractStep},
};

const TITLE_ID: &str = "contract-edit-title";

#[component]
pub(crate) fn ContractEditView(id: Option<String>, section: Option<String>) -> Element {
    let store = use_context::<ContractStore>();
    let contract = id.as_deref().and_then(|id| store.find(id));
    let mut new_contract_draft = store.new_contract_draft();
    let mut is_draft_toast_visible = use_context::<Signal<bool>>();
    let existing_draft = use_signal(|| {
        contract
            .as_ref()
            .map(ContractDraft::from)
            .unwrap_or_default()
    });
    let step = use_signal(|| {
        id.as_ref()
            .and(section.as_deref())
            .and_then(ContractStep::from_query)
            .unwrap_or_default()
    });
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
            t!("edit-contract"),
            Some(contract.basics.provider_name.clone()),
        ),
        None if is_new => (t!("contract-add"), Some(t!("save-minimum"))),
        None => (t!("contract-not-found"), None),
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
                        on_saved: move |_| {
                            if is_new {
                                new_contract_draft.set(ContractDraft::default());
                            }
                            closing.set(true);
                        },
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
    contract_id: Option<String>,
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
                let result = store.save(contract_id.as_deref(), |id| draft.read().build(id, store.today()));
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
                ContractStep::ReminderRules => rsx! { FormReminderRules { draft } },
            }
            ContractFormActions { form_id, draft, step, on_cancel }
        }
    }
}
