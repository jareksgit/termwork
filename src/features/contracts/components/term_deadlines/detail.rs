use chrono::NaiveDate;
use dioxus::prelude::*;

use crate::{
    domain::{
        days_remaining, display_date, format_date, ContractDates, ContractModel, Status,
        TermDeadlines,
    },
    features::contracts::edit::ContractStep,
};

use super::super::{ContractSectionHeading, DetailRow};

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

#[component]
fn TermHighlight(
    terms: TermDeadlines,
    dates: ContractDates,
    status: Status,
    today: NaiveDate,
) -> Element {
    let (label, value, explanation, remaining) = if let Some(deadline) = dates.deadline {
        let explanation = if deadline < today {
            "Der hinterlegte Kündigungstermin liegt in der Vergangenheit.".to_string()
        } else if dates.manual {
            "Einmalig hinterlegter Kündigungstermin.".to_string()
        } else if let Some(end) = dates.earliest_end {
            if dates
                .current_period_end
                .is_some_and(|current| end > current)
            {
                format!("Die Frist der aktuellen Laufzeit ist verstrichen. Kündige bis dahin, damit dein Vertrag am {} endet.", display_date(end))
            } else {
                format!("Damit dein Vertrag am {} endet.", display_date(end))
            }
        } else {
            "Bis zu diesem Tag kannst du kündigen.".to_string()
        };
        (
            "Kündigen bis",
            display_date(deadline),
            explanation,
            Some(days_remaining(deadline, today)),
        )
    } else if let Some(end) = dates.final_end {
        (
            "Vertragsende",
            display_date(end),
            if status == Status::Ended || end < today {
                "Der Vertrag ist beendet.".to_string()
            } else if terms.model == ContractModel::Fixed {
                "Dein Vertrag endet automatisch.".to_string()
            } else {
                "Bestätigtes Vertragsende.".to_string()
            },
            (status != Status::Ended && end >= today).then(|| days_remaining(end, today)),
        )
    } else if status == Status::Cancelled {
        (
            "Vertragsende",
            "Noch unbekannt".to_string(),
            "Ergänze das bestätigte Vertragsende, sobald du es kennst.".to_string(),
            None,
        )
    } else if status == Status::Ended {
        (
            "Vertragsende",
            "Beendet".to_string(),
            "Das tatsächliche Enddatum ist noch unbekannt.".to_string(),
            None,
        )
    } else if terms.model == ContractModel::Fixed {
        (
            "Vertragsende",
            "Noch unbekannt".to_string(),
            "Dein Vertrag endet automatisch. Ergänze das Datum, sobald du es kennst.".to_string(),
            None,
        )
    } else if let Some(end) = dates
        .earliest_end
        .filter(|_| terms.model == ContractModel::OpenEnded && terms.notice.is_some())
    {
        (
            "Kündigung",
            "Flexibel kündbar".to_string(),
            format!(
                "Frühestes Vertragsende bei Kündigung heute ist der {}.",
                display_date(end)
            ),
            None,
        )
    } else {
        (
            "Kündigung",
            "Noch unbekannt".to_string(),
            "Ergänze die Vertragsbedingungen, damit termwork deine Termine berechnen kann."
                .to_string(),
            None,
        )
    };
    rsx! {
        div { class: "ContractTermHighlight",
            div { class: "ContractTermHighlight__heading",
                span { "{label}" }
                if let Some(remaining) = remaining {
                    span { class: "ContractTermHighlight__remaining", "{remaining}" }
                }
            }
            strong { "{value}" }
            p { "{explanation}" }
        }
    }
}
