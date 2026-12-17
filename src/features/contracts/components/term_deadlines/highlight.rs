use chrono::NaiveDate;
use dioxus::prelude::*;

use crate::domain::{
    days_remaining, display_date, ContractDates, ContractModel, Status, TermDeadlines,
};

#[component]
pub(super) fn TermHighlight(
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
        div { class: "ContractTermHighlight", aria_live: "polite",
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
