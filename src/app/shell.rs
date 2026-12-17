use dioxus::prelude::*;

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
            AppHeader {}
            AppNav {}
            main { class: "AppShell__main", Outlet::<Route> {} }
            if is_draft_toast_visible() {
                Toast {
                    message: "Entwurf gespeichert".to_string(),
                    on_dismiss: move |_| is_draft_toast_visible.set(false),
                    action_label: Some("Verwerfen".to_string()),
                    on_action: move |_| {
                        new_contract_draft.set(ContractDraft::default());
                        is_draft_toast_visible.set(false);
                    },
                }
            }
        }
    }
}
