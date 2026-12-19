use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::Route,
    components::ViewHeading,
    features::contracts::store::{ContractStore, SaveContractError},
};

use super::{
    super::components::{FormBasics, FormBillingSchedules, FormDetails, FormTermDeadlines},
    form::{ContractDraft, ContractFormId, ContractStep},
};

#[component]
pub(crate) fn ContractCreateView() -> Element {
    let store = use_context::<ContractStore>();
    let mut draft = store.new_contract_draft();
    let mut is_draft_toast_visible = use_context::<Signal<bool>>();
    let mut error = use_signal(|| None::<(ContractStep, &'static str)>);
    let mut saved = use_signal(|| false);
    let nav = use_navigator();
    let form_id = ContractFormId::New;
    use_context_provider(|| form_id);

    use_effect(move || {
        is_draft_toast_visible.set(false);
        document::eval("window.scrollTo(0, 0);");
    });

    use_drop(move || {
        if draft.try_peek().is_ok_and(|draft| draft.is_dirty()) {
            if let Ok(mut visible) = is_draft_toast_visible.try_write() {
                *visible = true;
            }
        }
    });

    use_effect(move || {
        if error().is_some() {
            document::eval(
                "const error = document.querySelector('#new-contract-form .CreateContract__error');\n\
                 error?.focus({ preventScroll: true });\n\
                 error?.scrollIntoView({ block: 'center' });",
            );
        }
    });

    rsx! {
        div { class: "ContractCreateView",
            ViewHeading {
                title: t!("contract-add"),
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
                        store.save(None, draft.payment_method(), |id| draft.build(id, store.today()))
                    };
                    match result {
                        Ok(()) => {
                            saved.set(true);
                            draft.set(ContractDraft::default());
                            nav.replace(Route::Contracts {});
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
