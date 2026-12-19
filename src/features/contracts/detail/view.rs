use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::{AppContext, Route},
    components::{icons::EditIcon, Badge, ButtonLink, ButtonVariant, Notification},
    features::contracts::{
        models::{format_billing_amount, Status, TermEvent, TermEventKind},
        store::ContractStore,
    },
};

use super::super::components::{
    status_badge_variant, CategoryLabel, CostSummaryCard, DeadlineBadge, SectionBillingSchedules,
    SectionDetails, SectionTermDeadlines,
};

const TITLE_ID: &str = "contract-details-title";

#[component]
pub(crate) fn ContractDetailView(id: String) -> Element {
    let store = use_context::<ContractStore>();
    let contract = store.find(&id);
    let today = store.today();
    let date_format = use_context::<AppContext>().date_format();
    let has_contract = contract.is_some();

    use_effect(|| {
        document::eval("window.scrollTo(0, 0);");
    });

    rsx! {
        article { class: "ContractDetailView",
            aria_labelledby: has_contract.then_some(TITLE_ID),
            aria_label: (!has_contract).then(|| t!("contract-not-found")),
            div { class: "ContractDetailView__navigation",
                Link {
                    to: Route::Contracts {},
                    class: "ContractDetailView__back",
                    span { aria_hidden: "true", "←" }
                    {t!("back-to-contracts")}
                }
                if has_contract {
                    ButtonLink {
                        to: Route::ContractEdit { id: Some(id.clone()), section: None },
                        variant: ButtonVariant::Icon,
                        aria_label: t!("edit-contract"),
                        EditIcon {}
                    }
                }
            }
            if let Some(contract) = contract {
                {
                    let status = contract.basics.status;
                    let dates = contract.term_deadlines.calculate(today, status);
                    let current = contract.current_billing_term(today);
                    let term = current.or_else(|| contract.billing_schedules.ordered().into_iter().next());
                    let value = term.map_or_else(|| t!("price-unknown"), format_billing_amount);
                    let billing_label = term.map(|term| {
                        if current.is_some() {
                            term.billing_cycle.label()
                        } else {
                            t!("planned-billing", cycle: term.billing_cycle.label())
                        }
                    });
                    let event = dates.deadline.map(|date| TermEvent { date, kind: TermEventKind::Cancellation })
                        .or_else(|| dates.final_end.map(|date| TermEvent { date, kind: TermEventKind::End }));
                    rsx! {
                        div { class: "ContractDetails",
                            CostSummaryCard {
                                label: rsx! { CategoryLabel { category: contract.basics.category.clone() } },
                                title: contract.basics.provider_name.clone(),
                                title_id: TITLE_ID,
                                value,
                                status: rsx! { Badge { variant: status_badge_variant(status), label: rsx! { "{status.label()}" }, icon: "●" } },
                                interval: billing_label,
                                additional: rsx! {
                                    div { class: "CostSummaryCard__highlight",
                                        if let Some(event) = event {
                                            span { "{event.kind.label()} · {date_format.display_date(event.date)}" }
                                            if status != Status::Ended {
                                                DeadlineBadge { date: event.date, today }
                                            }
                                        } else {
                                            span { {t!("no-known-deadline")} }
                                        }
                                    }
                                },
                            }
                            SectionBillingSchedules { schedules: contract.billing_schedules }
                            SectionTermDeadlines { terms: contract.term_deadlines, status, today, dates }
                            SectionDetails { details: contract.details }
                        }
                    }
                }
            } else {
                Notification {
                    headline: t!("contract-not-found"),
                    description: t!("contract-unavailable"),
                }
            }
        }
    }
}
