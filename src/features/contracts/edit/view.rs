use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::Route,
    components::{Button, ButtonIcon, ButtonVariant, ViewHeading},
    features::contracts::store::ContractStore,
};

use super::{
    delete_confirmation::DeleteConfirmation,
    form::{ContractDraft, ContractFormId, ContractStep},
    form_view::ContractForm,
};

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
    let nav = use_navigator();
    let mut confirming_delete = use_signal(|| false);
    let delete_id = id.clone();
    let initial_section = section.as_deref().and_then(ContractStep::from_query);

    use_effect(move || {
        if let Some(step) = initial_section {
            let heading_id = ContractFormId::Edit.field(&format!("section-{}", step.query_value()));
            document::eval(&format!(
                "document.getElementById('{heading_id}')?.scrollIntoView({{ block: 'start' }});"
            ));
        } else {
            document::eval("window.scrollTo(0, 0);");
        }
    });

    rsx! {
        if let Some(contract) = contract {
            ContractForm {
                draft,
                contract_id: id.clone(),
                on_saved: move |_| {
                    nav.replace(Route::ContractDetail { id: id.clone() });
                },
            }
            div { class: "ContractEditView__actions",
                Button {
                    variant: ButtonVariant::IconText(ButtonIcon::Trash),
                    onclick: move |_| confirming_delete.set(true),
                    {t!("delete-contract")}
                }
            }
            if confirming_delete() {
                DeleteConfirmation {
                    provider: contract.basics.provider_name,
                    on_cancel: move |_| confirming_delete.set(false),
                    on_confirm: move |_| {
                        store.delete(&delete_id);
                        nav.replace(Route::Contracts {});
                    },
                }
            }
        } else {
            div { class: "ContractFormView ContractEditView",
                ViewHeading {
                    title: t!("contract-not-found"),
                    subtitle: t!("contract-unavailable"),
                }
            }
        }
    }
}
