use dioxus::prelude::*;

use super::AppShell;
use crate::features::{
    analytics::AnalyticsView,
    contracts::{create::CreateContractView, detail::ContractDetailView, list::ContractsListView},
    dashboard::DashboardView,
};

#[derive(Routable, Clone, PartialEq)]
pub(crate) enum Route {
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
fn Home() -> Element {
    rsx! { DashboardView {} }
}

#[component]
fn ContractsLayout() -> Element {
    rsx! {
        ContractsListView {}
        Outlet::<Route> {}
    }
}

#[component]
fn Contracts() -> Element {
    rsx! {}
}

#[component]
fn NewContract() -> Element {
    rsx! { CreateContractView {} }
}

#[component]
fn ContractDetail(id: String) -> Element {
    rsx! { ContractDetailView { key: "{id}", id } }
}

#[component]
fn Analytics() -> Element {
    rsx! { AnalyticsView {} }
}
