use dioxus::prelude::*;

use super::AppShell;
use crate::features::{
    analytics::AnalyticsView,
    contracts::{
        detail::ContractDetailView,
        edit::{ContractCreateView, ContractEditView},
        list::{ContractSort, ContractsListView},
    },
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
    let query = use_signal(String::new);
    let selected_category = use_signal(|| "all".to_string());
    let selected_status = use_signal(|| None);
    let sort_order = use_signal(ContractSort::default);
    let route = use_route::<Route>();

    rsx! {
        match route {
            Route::ContractDetail { id } => rsx! {
                ContractDetailView { key: "{id}", id }
            },
            Route::ContractEdit { .. } => rsx! {},
            _ => rsx! {
                ContractsListView { query, selected_category, selected_status, sort_order }
            },
        }
        Outlet::<Route> {}
    }
}

#[component]
fn Contracts() -> Element {
    rsx! {}
}

#[component]
fn ContractDetail(id: String) -> Element {
    rsx! {}
}

#[component]
fn ContractEdit(id: Option<String>, section: Option<String>) -> Element {
    rsx! {
        if let Some(id) = id {
            ContractEditView { key: "{id}:{section:?}", id, section }
        } else {
            ContractCreateView {}
        }
    }
}

#[component]
fn Analytics() -> Element {
    rsx! { AnalyticsView {} }
}

#[component]
fn Settings() -> Element {
    rsx! { SettingsView {} }
}
