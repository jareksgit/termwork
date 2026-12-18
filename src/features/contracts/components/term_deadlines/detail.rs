use chrono::NaiveDate;
use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::AppContext,
    features::contracts::{
        edit::ContractStep,
        models::{ContractDates, ContractModel, Status, TermDeadlines},
    },
};

use super::{
    super::{ContractSectionHeading, DetailRow},
    highlight::TermHighlight,
};

#[component]
pub(in crate::features::contracts) fn SectionTermDeadlines(
    terms: TermDeadlines,
    contract_id: String,
    status: Status,
    today: NaiveDate,
    dates: ContractDates,
) -> Element {
    let date_format = use_context::<AppContext>().date_format();
    let final_end = terms
        .end_date
        .as_deref()
        .map(|date| date_format.format_date(date))
        .unwrap_or_else(|| {
            if matches!(status, Status::Cancelled | Status::Ended) {
                t!("unknown")
            } else {
                match terms.model {
                    ContractModel::MonthlySubscription | ContractModel::Recurring => {
                        t!("open-auto")
                    }
                    ContractModel::OpenEnded => t!("indefinite"),
                    _ => t!("unknown"),
                }
            }
        });
    let first_term = terms
        .first_term
        .map(|term| {
            let label = term.label();
            if dates.first_end.is_some_and(|date| date < today) {
                t!("term-completed", term: label)
            } else {
                label
            }
        })
        .or_else(|| (terms.model == ContractModel::OpenEnded).then(|| t!("no-minimum-term")));
    let period = dates
        .current_period_start
        .zip(dates.current_period_end)
        .map(|(start, end)| {
            format!(
                "{} – {}",
                date_format.display_date(start),
                date_format.display_date(end)
            )
        });

    rsx! {
        section { class: "ContractSection",
            ContractSectionHeading { step: ContractStep::TermDeadlines, contract_id }
            TermHighlight { terms: terms.clone(), dates, status, today }
            dl { class: "ContractSection__facts",
                DetailRow { label: t!("contract-start"), value: Some(terms.start_date.as_deref().map(|date| date_format.format_date(date)).unwrap_or_else(|| t!("unknown"))) }
                DetailRow { label: t!("contract-model"), value: Some(terms.model.label()) }
                if let Some(start) = terms.term_start_date.as_deref().filter(|start| Some(*start) != terms.start_date.as_deref()) {
                    DetailRow { label: t!("alternate-term-start"), value: Some(date_format.format_date(start)) }
                }
                if let Some(period) = period {
                    DetailRow { label: t!("current-term"), value: Some(period) }
                }
                if let Some(renewal) = dates.next_renewal {
                    DetailRow { label: t!("next-renewal"), value: Some(date_format.display_date(renewal)) }
                }
                if let Some(end) = dates.earliest_end.filter(|_| terms.model.has_first_term() && terms.end_date.is_none()) {
                    DetailRow { label: t!("earliest-end"), value: Some(date_format.display_date(end)) }
                }
                if terms.model.has_first_term() {
                    DetailRow { label: t!("first-term"), value: Some(first_term.unwrap_or_else(|| t!("unknown"))) }
                    if terms.model.is_recurring() {
                        DetailRow { label: t!("renewal"), value: Some(terms.renewal_interval().map(|term| term.renewal_label()).unwrap_or_else(|| t!("unknown"))) }
                    }
                    DetailRow { label: t!("notice-period"), value: Some(terms.notice_label()) }
                }
                DetailRow { label: t!("contract-end"), value: Some(final_end) }
            }
        }
    }
}
