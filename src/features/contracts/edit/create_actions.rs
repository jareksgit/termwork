use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::Route,
    components::{Button, ButtonLink, ButtonVariant},
};

use super::form::ContractFormId;

#[component]
pub(crate) fn ContractCreateActions() -> Element {
    rsx! {
        ButtonLink { to: Route::Contracts {}, variant: ButtonVariant::Soft, {t!("cancel")} }
        Button {
            variant: ButtonVariant::Primary,
            submit: true,
            form: ContractFormId::New.form(),
            {t!("save")}
        }
    }
}
