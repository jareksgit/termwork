use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    components::ViewHeading,
    features::contracts::store::{ContractStore, SaveContractError},
};

use super::{
    super::components::{FormBasics, FormBillingSchedules, FormDetails, FormTermDeadlines},
    form::{ContractDraft, ContractFormId, ContractStep},
};

#[component]
pub(super) fn ContractForm(
    draft: Signal<ContractDraft>,
    contract_id: Option<String>,
    on_saved: EventHandler<()>,
) -> Element {
    let store = use_context::<ContractStore>();
    let mut error = use_signal(|| None::<(ContractStep, &'static str)>);
    let mut saved = use_signal(|| false);
    let form_id = if contract_id.is_some() {
        ContractFormId::Edit
    } else {
        ContractFormId::New
    };
    let (class, title) = match form_id {
        ContractFormId::New => ("ContractFormView ContractCreateView", t!("contract-add")),
        ContractFormId::Edit => ("ContractFormView ContractEditView", t!("edit-contract")),
    };
    use_context_provider(|| form_id);

    use_effect(move || {
        if error().is_some() {
            document::eval(&format!(
                "const error = document.querySelector('#{} .CreateContract__error');\n\
                 error?.focus({{ preventScroll: true }});\n\
                 error?.scrollIntoView({{ block: 'center' }});",
                form_id.form(),
            ));
        }
    });

    rsx! {
        div { class,
            ViewHeading {
                title,
                subtitle: t!("save-minimum"),
            }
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
                        store.save(contract_id.as_deref(), draft.payment_method(), |id| draft.build(id, store.today()))
                    };
                    match result {
                        Ok(()) => {
                            saved.set(true);
                            on_saved.call(());
                        }
                        Err(SaveContractError::Invalid(validation)) => error.set(Some(validation)),
                        Err(SaveContractError::Missing) => error.set(Some((ContractStep::Basics, "contract-unavailable"))),
                    }
                },
                for step in ContractStep::ALL {
                    {
                        let heading_id = form_id.field(&format!("section-{}", step.query_value()));
                        let heading = rsx! {
                            h2 { id: heading_id.clone(), "{step.label()}" }
                            if let Some((error_step, message)) = error() {
                                if error_step == step {
                                    p { class: "CreateContract__error", role: "alert", tabindex: "-1", {t!(message)} }
                                }
                            }
                        };
                        rsx! {
                            section {
                                key: "{step.query_value()}",
                                class: "CreateContract__section",
                                aria_labelledby: heading_id,
                                match step {
                                    ContractStep::TermDeadlines => rsx! { FormTermDeadlines { draft, heading } },
                                    ContractStep::BillingSchedules => rsx! { FormBillingSchedules { draft, heading } },
                                    _ => rsx! {
                                        div { class: "CreateContract__card",
                                            {heading}
                                            match step {
                                                ContractStep::Basics => rsx! { FormBasics { draft } },
                                                ContractStep::Details => rsx! { FormDetails { draft } },
                                                _ => rsx! {},
                                            }
                                        }
                                    },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
