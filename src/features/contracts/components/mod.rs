mod basics;
mod billing_schedules;
mod category_label;
mod cost_summary_card;
mod deadline_badge;
mod details;
mod form_card_action;
mod form_row;
mod monthly_fixed_costs_card;
mod term_deadlines;
mod upcoming_deadline_card;

pub(super) use basics::{status_badge_variant, BasicsDraft, FormBasics};
pub(super) use billing_schedules::{
    BillingSchedulesDraft, FormBillingSchedules, SectionBillingSchedules,
};
pub(crate) use category_label::CategoryLabel;
pub(crate) use cost_summary_card::CostSummaryCard;
pub(super) use deadline_badge::DeadlineBadge;
pub(super) use details::{DetailsDraft, FormDetails, SectionDetails};
use form_card_action::FormCardAction;
use form_row::FormRow;
pub(crate) use monthly_fixed_costs_card::MonthlyFixedCostsCard;
pub(super) use term_deadlines::{FormTermDeadlines, SectionTermDeadlines, TermDeadlinesDraft};
pub(crate) use upcoming_deadline_card::UpcomingDeadlineCard;

use dioxus::prelude::*;
use crate::{
    components::{DateInput, Input, InputField, InputLayout},
    features::contracts::models::is_valid_date,
};

use super::edit::ContractFormId;

#[component]
fn DetailRow(
    #[props(into)] label: String,
    #[props(!optional)] value: Option<String>,
    #[props(default)] stacked: bool,
) -> Element {
    rsx! {
        div { class: if stacked { "DetailRow DetailRow--stacked" } else { "DetailRow" },
            dt { "{label}" }
            dd { {value.as_deref().unwrap_or("—")} }
        }
    }
}

#[component]
fn FormField(
    #[props(into)] id: String,
    #[props(into)] label: String,
    value: String,
    #[props(default = "text")] input_type: &'static str,
    #[props(default)] layout: InputLayout,
    inputmode: Option<&'static str>,
    #[props(into)] help: Option<String>,
    on_change: EventHandler<String>,
) -> Element {
    let id = use_context::<ContractFormId>().field(&id);
    let help_id = format!("{id}-help");
    let described_by = help.as_ref().map(|_| help_id.clone());

    rsx! {
        FormRow {
            InputField {
                id: id.clone(),
                label,
                layout,
                help: help.map(|help| rsx! { p { id: help_id, class: "ContractForm__help", "{help}" } }),
                if input_type == "date" {
                    DateInput { id, value, described_by, on_value_change: on_change }
                } else {
                    Input { id, r#type: input_type, inputmode, value, aria_describedby: described_by, on_value_change: on_change }
                }
            }
        }
    }
}

fn optional_text(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

fn optional_date(value: &str, message: &'static str) -> Result<Option<String>, &'static str> {
    let date = optional_text(value);
    if date.as_deref().is_some_and(|date| !is_valid_date(date)) {
        return Err(message);
    }
    Ok(date)
}

fn new_ids<'a>(
    contract_id: &'a str,
    kind: &'static str,
    existing: impl Iterator<Item = &'a str> + Clone + 'a,
) -> impl Iterator<Item = String> + 'a {
    (1..)
        .map(move |number| format!("{contract_id}-{kind}-{number}"))
        .filter(move |id| !existing.clone().any(|existing_id| existing_id == id))
}
