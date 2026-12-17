use chrono::NaiveDate;
use dioxus::prelude::*;

use crate::{
    domain::{display_date, format_date, ContractDates, ContractModel, Status, TermDeadlines},
    features::contracts::edit::ContractStep,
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
    let final_end = terms
        .end_date
        .as_deref()
        .map(format_date)
        .unwrap_or_else(|| {
            if matches!(status, Status::Cancelled | Status::Ended) {
                "Unbekannt".to_string()
            } else {
                match terms.model {
                    ContractModel::MonthlySubscription | ContractModel::Recurring => {
                        "Offen · verlängert sich automatisch".to_string()
                    }
                    ContractModel::OpenEnded => "Unbefristet".to_string(),
                    _ => "Unbekannt".to_string(),
                }
            }
        });
    let first_term = terms
        .first_term
        .map(|term| {
            let label = term.label();
            if dates.first_end.is_some_and(|date| date < today) {
                format!("{label} · erfüllt")
            } else {
                label
            }
        })
        .or_else(|| {
            (terms.model == ContractModel::OpenEnded).then(|| "Keine Mindestlaufzeit".to_string())
        });
    let period = dates
        .current_period_start
        .zip(dates.current_period_end)
        .map(|(start, end)| format!("{} – {}", display_date(start), display_date(end)));

    rsx! {
        section { class: "ContractSection",
            ContractSectionHeading { step: ContractStep::TermDeadlines, contract_id }
            TermHighlight { terms: terms.clone(), dates, status, today }
            dl { class: "ContractSection__facts",
                DetailRow { label: "Vertragsbeginn", value: Some(terms.start_date.as_deref().map(format_date).unwrap_or_else(|| "Unbekannt".to_string())) }
                DetailRow { label: "Vertragsmodell", value: Some(terms.model.label().to_string()) }
                if let Some(start) = terms.term_start_date.as_deref().filter(|start| Some(*start) != terms.start_date.as_deref()) {
                    DetailRow { label: "Abweichender Laufzeitbeginn", value: Some(format_date(start)) }
                }
                if let Some(period) = period {
                    DetailRow { label: "Aktuelle Laufzeit", value: Some(period) }
                }
                if let Some(renewal) = dates.next_renewal {
                    DetailRow { label: "Nächste Verlängerung", value: Some(display_date(renewal)) }
                }
                if let Some(end) = dates.earliest_end.filter(|_| terms.model.has_first_term() && terms.end_date.is_none()) {
                    DetailRow { label: "Frühestes Vertragsende", value: Some(display_date(end)) }
                }
                if terms.model.has_first_term() {
                    DetailRow { label: "Erste Laufzeit", value: Some(first_term.unwrap_or_else(|| "Unbekannt".to_string())) }
                    if terms.model.is_recurring() {
                        DetailRow { label: "Verlängerung", value: Some(terms.renewal_interval().map(|term| term.renewal_label()).unwrap_or_else(|| "Unbekannt".to_string())) }
                    }
                    DetailRow { label: "Kündigungsfrist", value: Some(terms.notice_label()) }
                }
                DetailRow { label: "Vertragsende", value: Some(final_end) }
            }
        }
    }
}
