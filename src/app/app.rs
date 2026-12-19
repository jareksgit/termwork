use dioxus::prelude::*;
use dioxus_i18n::t;

use super::{context::use_app_context_provider, Route};
use crate::features::contracts::store::use_contract_store_provider;

// The web entry point links to this stable path in index.html.
#[used]
static FAVICON: Asset = asset!(
    "/assets/favicon.ico",
    AssetOptions::builder().with_hash_suffix(false)
);
const TOKENS_CSS: Asset = asset!("/assets/token.css");
const APP_CSS: Asset = asset!("/assets/main.css");

#[component]
pub(crate) fn App() -> Element {
    use_app_context_provider();
    use_contract_store_provider();

    rsx! {
        if cfg!(not(target_arch = "wasm32")) {
            document::Link { rel: "icon", href: FAVICON }
        }
        document::Stylesheet { href: TOKENS_CSS }
        document::Stylesheet { href: APP_CSS }
        document::Title { {t!("app-title")} }
        Router::<Route> {}
    }
}
