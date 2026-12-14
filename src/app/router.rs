use dioxus::prelude::*;

use super::AppShell;
use crate::features::{
    analytics::AnalyticsView,
    contracts::{detail::ContractDetailView, edit::ContractEditView, list::ContractsListView},
    dashboard::DashboardView,
    settings::SettingsView,
};

#[derive(Routable, Clone, PartialEq)]
pub(crate) enum Route {
    #[layout(AppShell)]
    #[layout(DashboardLayout)]
    #[route("/")]
    Home {},
    #[route("/settings")]
    Settings {},
    #[end_layout]
    #[layout(ContractsLayout)]
    #[route("/contracts")]
    Contracts {},
    #[route("/contracts/edit?:section&:id")]
    ContractEdit {
        section: Option<String>,
        id: Option<String>,
    },
    #[route("/contracts/:id")]
    ContractDetail { id: String },
    #[end_layout]
    #[route("/analytics")]
    Analytics {},
}

#[component]
fn Home() -> Element {
    rsx! {}
}

#[component]
fn DashboardLayout() -> Element {
    rsx! {
        DashboardView {}
        Outlet::<Route> {}
    }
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
fn ContractEdit(id: Option<String>, section: Option<String>) -> Element {
    rsx! { ContractEditView { key: "{id:?}:{section:?}", id, section } }
}

#[component]
fn Analytics() -> Element {
    rsx! { AnalyticsView {} }
}

#[component]
fn Settings() -> Element {
    rsx! { SettingsView {} }
}
