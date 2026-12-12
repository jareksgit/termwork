mod components;
mod data;
mod domain;
mod views;

use dioxus::prelude::*;

use components::{app::AppShell, detail::Details};
use data::seed_contracts;
use views::{AnalyticsPage, ContractsPage, HomePage, NewContractPage};

const FAVICON: Asset = asset!("/assets/favicon.ico");
const TOKENS_CSS: Asset = asset!("/assets/token.css");
const APP_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[derive(Routable, Clone, PartialEq)]
enum Route {
    #[layout(AppShell)]
    #[route("/")]
    Home {},
    #[route("/contracts/new")]
    NewContract {},
    #[layout(ContractsLayout)]
    #[route("/contracts")]
    Contracts {},
    #[route("/contracts/:id")]
    ContractDetail { id: String },
    #[end_layout]
    #[route("/analytics")]
    Analytics {},
}

#[component]
fn App() -> Element {
    use_context_provider(|| Signal::new(seed_contracts()));

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Stylesheet { href: TOKENS_CSS }
        document::Stylesheet { href: APP_CSS }
        Router::<Route> {}
    }
}

#[component]
fn Home() -> Element {
    rsx! { HomePage {} }
}

#[component]
fn ContractsLayout() -> Element {
    rsx! {
        ContractsPage {}
        Outlet::<Route> {}
    }
}

#[component]
fn Contracts() -> Element {
    rsx! {}
}

#[component]
fn NewContract() -> Element {
    rsx! { NewContractPage {} }
}

#[component]
fn ContractDetail(id: String) -> Element {
    rsx! { Details { key: "{id}", id } }
}

#[component]
fn Analytics() -> Element {
    rsx! { AnalyticsPage {} }
}
