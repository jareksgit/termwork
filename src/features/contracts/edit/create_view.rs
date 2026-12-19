use crate::{app::Route, features::contracts::store::ContractStore};
use dioxus::prelude::*;

use super::{form::ContractDraft, form_view::ContractForm};

#[component]
pub(crate) fn ContractCreateView() -> Element {
    let store = use_context::<ContractStore>();
    let mut draft = store.new_contract_draft();
    let mut is_draft_toast_visible = use_context::<Signal<bool>>();
    let nav = use_navigator();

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

    rsx! {
        ContractForm {
            draft,
            on_saved: move |_| {
                draft.set(ContractDraft::default());
                nav.replace(Route::Contracts {});
            },
        }
    }
}
