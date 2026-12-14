mod header;
mod nav;
mod router;
mod shell;

pub(crate) use router::Route;
pub(crate) use shell::AppShell;

use dioxus::prelude::*;

use crate::features::contracts::store::use_contract_store_provider;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const TOKENS_CSS: Asset = asset!("/assets/token.css");
const APP_CSS: Asset = asset!("/assets/main.css");

#[component]
pub(crate) fn App() -> Element {
    use_contract_store_provider();

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Stylesheet { href: TOKENS_CSS }
        document::Stylesheet { href: APP_CSS }
        Router::<Route> {}
    }
}
