use dioxus::prelude::*;

use super::AppShell;
use crate::features::{
    analytics::AnalyticsView,
    contracts::{detail::ContractDetailView, edit::ContractEditView, list::ContractsListView},
    dashboard::DashboardView,
};

#[derive(Routable, Clone, PartialEq)]
pub(crate) enum Route {
    #[layout(AppShell)]
    #[route("/")]
    Home {},
    #[layout(ContractsLayout)]
    #[route("/contracts")]
    Contracts {},
    #[route("/contracts/edit?:id")]
    ContractEdit { id: Option<String> },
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
fn ContractDetail(id: String) -> Element {
    rsx! { ContractDetailView { key: "{id}", id } }
}

#[component]
fn ContractEdit(id: Option<String>) -> Element {
    rsx! { ContractEditView { key: "{id:?}", id } }
}

#[component]
fn Analytics() -> Element {
    rsx! { AnalyticsView {} }
}
