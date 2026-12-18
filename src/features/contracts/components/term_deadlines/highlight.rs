use chrono::NaiveDate;
use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::app::AppContext;
use crate::features::contracts::models::{
    days_remaining, ContractDates, ContractModel, Status, TermDeadlines,
};

#[component]
pub(super) fn TermHighlight(
    terms: TermDeadlines,
    dates: ContractDates,
    status: Status,
    today: NaiveDate,
) -> Element {
    let date_format = use_context::<AppContext>().date_format();
    let (label, value, explanation, remaining) = if let Some(deadline) = dates.deadline {
        let explanation = if deadline < today {
            t!("deadline-past")
        } else if dates.manual {
            t!("deadline-one-time")
        } else if let Some(end) = dates.earliest_end {
            if dates
                .current_period_end
                .is_some_and(|current| end > current)
            {
                t!("deadline-missed-help", date: date_format.display_date(end))
            } else {
                t!("deadline-end-help", date: date_format.display_date(end))
            }
        } else {
            t!("cancel-until-help")
        };
        (
            t!("cancel-by"),
            date_format.display_date(deadline),
            explanation,
            Some(days_remaining(deadline, today)),
        )
    } else if let Some(end) = dates.final_end {
        (
            t!("contract-end"),
            date_format.display_date(end),
            if status == Status::Ended || end < today {
                t!("contract-ended")
            } else if terms.model == ContractModel::Fixed {
                t!("contract-ends-auto")
            } else {
                t!("confirmed-end-description")
            },
            (status != Status::Ended && end >= today).then(|| days_remaining(end, today)),
        )
    } else if status == Status::Cancelled {
        (
            t!("contract-end"),
            t!("not-yet-known"),
            t!("add-confirmed-end"),
            None,
        )
    } else if status == Status::Ended {
        (
            t!("contract-end"),
            t!("status-ended"),
            t!("actual-end-unknown"),
            None,
        )
    } else if terms.model == ContractModel::Fixed {
        (
            t!("contract-end"),
            t!("not-yet-known"),
            t!("auto-end-unknown"),
            None,
        )
    } else if let Some(end) = dates
        .earliest_end
        .filter(|_| terms.model == ContractModel::OpenEnded && terms.notice.is_some())
    {
        (
            t!("cancellation"),
            t!("flexible-cancellation"),
            t!("cancellation-today-end", date: date_format.display_date(end)),
            None,
        )
    } else {
        (
            t!("cancellation"),
            t!("not-yet-known"),
            t!("terms-add").to_string(),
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
