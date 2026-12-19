use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::Route,
    components::{Button, ButtonLink, ButtonVariant},
    features::contracts::store::ContractStore,
};

use super::form::ContractFormId;

#[component]
pub(crate) fn ContractFormActions(id: Option<String>) -> Element {
    let store = use_context::<ContractStore>();
    let form_id = if id.is_some() {
        ContractFormId::Edit
    } else {
        ContractFormId::New
    };
    let has_form = id.as_ref().is_none_or(|id| store.find(id).is_some());
    let return_to = if let Some(id) = id.filter(|_| has_form) {
        Route::ContractDetail { id }
    } else {
        Route::Contracts {}
    };

    rsx! {
        div { class: "AppNav__links AppNav__links--single",
            ButtonLink { to: return_to, variant: ButtonVariant::Soft,
                if has_form { {t!("cancel")} } else { {t!("close")} }
            }
        }
        if has_form {
            Button {
                variant: ButtonVariant::Primary,
                submit: true,
                form: form_id.form(),
                {t!("save")}
            }
        }
    }
}
