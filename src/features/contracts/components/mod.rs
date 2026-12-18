mod basics;
mod billing_schedules;
mod contract_form_steps;
mod details;
mod reminder_rules;
mod term_deadlines;

pub(super) use basics::{status_badge_variant, BasicsDraft, FormBasics, SectionBasics};
pub(super) use billing_schedules::{
    BillingSchedulesDraft, FormBillingSchedules, SectionBillingSchedules,
};
pub(super) use contract_form_steps::ContractFormSteps;
pub(super) use details::{DetailsDraft, FormDetails, SectionDetails};
pub(super) use reminder_rules::{FormReminderRules, ReminderRulesDraft, SectionReminderRules};
pub(super) use term_deadlines::{FormTermDeadlines, SectionTermDeadlines, TermDeadlinesDraft};

use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::Route,
    components::{icons::EditIcon, ButtonLink, ButtonVariant, Input},
    features::contracts::models::is_valid_date,
};

use super::edit::{ContractFormId, ContractStep};

#[component]
fn ContractSectionHeading(step: ContractStep, contract_id: String) -> Element {
    let title = step.label();
    rsx! {
        header { class: "ContractSection__heading",
            h2 { "{title}" }
            ButtonLink {
                to: Route::ContractEdit {
                    id: Some(contract_id),
                    section: Some(step.query_value().to_string()),
                },
                variant: ButtonVariant::Icon,
                aria_label: t!("section-edit", section: title),
                EditIcon {}
            }
        }
    }
}

#[component]
fn DetailRow(#[props(into)] label: String, #[props(!optional)] value: Option<String>) -> Element {
    rsx! {
        div { class: "DetailRow",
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
    inputmode: Option<&'static str>,
    #[props(into)] help: Option<String>,
    on_change: EventHandler<String>,
) -> Element {
    let id = use_context::<ContractFormId>().field(&id);
    let help_id = format!("{id}-help");

    rsx! {
        div { class: "CreateContract__field",
            label { r#for: "{id}", "{label}" }
            Input { id: "{id}", r#type: input_type, inputmode, value, aria_describedby: help.as_ref().map(|_| help_id.clone()), on_value_change: on_change }
            if let Some(help) = help {
                p { id: "{help_id}", class: "ContractForm__help", "{help}" }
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
