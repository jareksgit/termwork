use dioxus::prelude::*;

use super::{header::AppHeader, nav::AppNav, Route};
use crate::{
    components::Toast,
    features::contracts::{edit::ContractDraft, store::ContractStore},
};

#[component]
pub fn AppShell() -> Element {
    let mut new_contract_draft = use_context::<ContractStore>().new_contract_draft();
    let mut is_draft_toast_visible = use_signal(|| false);
    use_context_provider(|| is_draft_toast_visible);

    rsx! {
        div { class: "AppShell",
            div { class: "AppShell__frame",
                AppHeader {}
                main { class: "AppShell__main", Outlet::<Route> {} }
                AppNav {}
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
}
