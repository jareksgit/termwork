use dioxus::prelude::*;
use dioxus_i18n::t;

use super::{header::AppHeader, nav::AppNav, AppContext, Route};
use crate::{
    components::Toast,
    features::contracts::{edit::ContractDraft, store::ContractStore},
};

#[component]
pub fn AppShell() -> Element {
    let app_context = use_context::<AppContext>();
    let mut new_contract_draft = use_context::<ContractStore>().new_contract_draft();
    let mut is_draft_toast_visible = use_signal(|| false);
    use_context_provider(|| is_draft_toast_visible);

    rsx! {
        div { class: "AppShell",
            "data-ui-theme": app_context.color_scheme().as_str(),
            "data-reduce-motion": app_context.reduce_motion().to_string(),
            AppHeader {
                navigation: rsx! {
                    div { class: "AppShell__navigation",
                        if is_draft_toast_visible() {
                            Toast {
                                message: t!("draft-saved"),
                                on_dismiss: move |_| is_draft_toast_visible.set(false),
                                action_label: Some(t!("discard")),
                                on_action: move |_| {
                                    new_contract_draft.set(ContractDraft::default());
                                    is_draft_toast_visible.set(false);
                                },
                            }
                        }
                        AppNav {}
                    }
                }
            }
            main { class: "AppShell__main", Outlet::<Route> {} }
        }
    }
}
