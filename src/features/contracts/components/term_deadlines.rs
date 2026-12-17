use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    components::{MultiInput, Select, SelectOption},
    domain::{cancellation_deadline, format_date, CancellationRule, NoticeUnit, TermDeadlines},
    features::contracts::edit::{ContractDraft, ContractFormId, ContractStep},
};

use super::{optional_date, optional_text, ContractSectionHeading, DetailRow, FormField};

const DEFAULT_REFERENCE: &str = "zum Ende der Mindestlaufzeit";
const NOTICE_REFERENCES: [&str; 3] = [
    DEFAULT_REFERENCE,
    "zum Vertragsende",
    "zum Ende des Verlängerungszeitraums",
];

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(in crate::features::contracts) struct TermDeadlinesDraft {
    start_date: String,
    end_date: String,
    deadline: Option<String>,
    rule_start_date: String,
    minimum_term_months: String,
    notice_period_value: String,
    notice_period_unit: NoticeUnit,
    notice_reference: String,
    auto_renew_months: String,
    original: Option<TermDeadlines>,
}

impl Default for TermDeadlinesDraft {
    fn default() -> Self {
        Self {
            start_date: String::new(),
            end_date: String::new(),
            deadline: None,
            rule_start_date: String::new(),
            minimum_term_months: String::new(),
            notice_period_value: String::new(),
            notice_period_unit: NoticeUnit::Months,
            notice_reference: DEFAULT_REFERENCE.to_string(),
            auto_renew_months: String::new(),
            original: None,
        }
    }
}

impl From<&TermDeadlines> for TermDeadlinesDraft {
    fn from(terms: &TermDeadlines) -> Self {
        let rule = &terms.cancellation_rule;
        let mut draft = Self {
            start_date: terms.start_date.clone().unwrap_or_default(),
            end_date: terms.end_date.clone().unwrap_or_default(),
            deadline: Some(terms.cancellation_deadline.clone().unwrap_or_default()),
            rule_start_date: rule.start_date.clone().unwrap_or_default(),
            minimum_term_months: rule
                .minimum_term_months
                .map(|value| value.to_string())
                .unwrap_or_default(),
            notice_period_value: rule
                .notice_period_value
                .map(|value| value.to_string())
                .unwrap_or_default(),
            notice_period_unit: rule.notice_period_unit,
            notice_reference: rule.notice_reference.clone(),
            auto_renew_months: rule
                .auto_renew_months
                .map(|value| value.to_string())
                .unwrap_or_default(),
            original: Some(terms.clone()),
        };

        if terms.cancellation_deadline.is_some()
            && terms.cancellation_deadline == rule.cancellation_deadline_cached
            && terms.cancellation_deadline == draft.calculated_deadline()
        {
            draft.deadline = None;
        }
        draft
    }
}

impl TermDeadlinesDraft {
    fn calculated_deadline(&self) -> Option<String> {
        let start = optional_text(&self.rule_start_date).unwrap_or_else(|| self.start_date.clone());
        cancellation_deadline(
            &start,
            self.minimum_term_months.parse().ok()?,
            self.notice_period_value.parse().ok()?,
            self.notice_period_unit,
        )
    }

    pub(in crate::features::contracts) fn has_deadline(&self) -> bool {
        self.build("")
            .is_ok_and(|terms| terms.cancellation_deadline.is_some())
    }

    pub(in crate::features::contracts) fn build(
        &self,
        id: &str,
    ) -> Result<TermDeadlines, &'static str> {
        let start_date = optional_date(
            &self.start_date,
            "Bitte gib einen gültigen Vertragsbeginn ein.",
        )?;
        let end_date = optional_date(&self.end_date, "Bitte gib ein gültiges Vertragsende ein.")?;
        let rule_start_date = optional_date(
            &self.rule_start_date,
            "Bitte gib einen gültigen Beginn für die Kündigungsregel ein.",
        )?;
        let minimum_term_months = months(
            &self.minimum_term_months,
            "Bitte gib eine gültige Mindestlaufzeit ein.",
        )?;
        let notice_period_value = optional_text(&self.notice_period_value)
            .map(|number| {
                number
                    .parse::<u16>()
                    .map_err(|_| "Bitte gib eine gültige Kündigungsfrist ein.")
            })
            .transpose()?;
        let auto_renew_months = months(
            &self.auto_renew_months,
            "Bitte gib eine gültige Verlängerung ein.",
        )?;
        let mut rule = CancellationRule {
            contract_id: id.to_string(),
            start_date: rule_start_date,
            minimum_term_months,
            notice_period_value,
            notice_period_unit: self.notice_period_unit,
            notice_reference: self.notice_reference.trim().to_string(),
            auto_renew_months,
            cancellation_deadline_cached: self.calculated_deadline(),
        };
        if let Some(original) = &self.original {
            let previous = &original.cancellation_rule;
            if rule.start_date.as_ref().or(start_date.as_ref())
                == previous
                    .start_date
                    .as_ref()
                    .or(original.start_date.as_ref())
                && rule.minimum_term_months == previous.minimum_term_months
                && rule.notice_period_value == previous.notice_period_value
                && rule.notice_period_unit == previous.notice_period_unit
            {
                rule.cancellation_deadline_cached = previous.cancellation_deadline_cached.clone();
            }
        }
        let cancellation_deadline = match &self.deadline {
            Some(value) => optional_date(value, "Bitte gib einen gültigen Kündigungstermin ein.")?,
            None => rule.cancellation_deadline_cached.clone(),
        };
        Ok(TermDeadlines {
            start_date,
            end_date,
            cancellation_deadline,
            cancellation_rule: rule,
        })
    }
}

fn months(value: &str, message: &'static str) -> Result<Option<u16>, &'static str> {
    optional_text(value)
        .map(|number| {
            number
                .parse::<u16>()
                .ok()
                .filter(|number| *number > 0)
                .ok_or(message)
        })
        .transpose()
}

#[component]
pub(in crate::features::contracts) fn SectionTermDeadlines(
    terms: TermDeadlines,
    contract_id: String,
) -> Element {
    let rule = terms.cancellation_rule;

    rsx! {
        section { class: "ContractSection",
            ContractSectionHeading { step: ContractStep::TermDeadlines, contract_id }
            dl { class: "ContractSection__facts",
                DetailRow { label: "Vertragsbeginn", value: terms.start_date.as_deref().map(format_date) }
                DetailRow { label: "Vertragsende", value: terms.end_date.as_deref().map(format_date) }
                DetailRow { label: "Spätester Kündigungstermin", value: terms.cancellation_deadline.as_deref().map(format_date) }
                if let Some(start) = rule.start_date.as_deref().filter(|start| Some(*start) != terms.start_date.as_deref()) {
                    DetailRow { label: "Beginn der Kündigungsregel", value: Some(format_date(start)) }
                }
                DetailRow { label: "Mindestlaufzeit", value: rule.minimum_term_months.map(|months| format!("{months} Monate")) }
                DetailRow { label: "Kündigungsfrist", value: rule.notice_period_value.map(|period| format!("{period} {}", rule.notice_period_unit.label())) }
                DetailRow { label: "Bezug der Kündigungsfrist", value: optional_text(&rule.notice_reference) }
                DetailRow { label: "Automatische Verlängerung", value: rule.auto_renew_months.map(|months| format!("+{months} Monate")) }
            }
        }
    }
}

#[component]
pub(in crate::features::contracts) fn FormTermDeadlines(
    mut draft: Signal<ContractDraft>,
) -> Element {
    let form_id = use_context::<ContractFormId>();
    let reference_id = form_id.field("notice-reference");
    let terms = &draft.read().term_deadlines;
    let deadline = terms.calculated_deadline();
    let mut reference_options = NOTICE_REFERENCES
        .map(|reference| SelectOption::new(reference, reference))
        .to_vec();
    reference_options.push(SelectOption::new("", "Keine Angabe"));
    if let Some(original) = &terms.original {
        let reference = original.cancellation_rule.notice_reference.as_str();
        if !reference.is_empty() && !NOTICE_REFERENCES.contains(&reference) {
            reference_options.push(SelectOption::new(reference, reference));
        }
    }

    rsx! {
        div { class: "CreateContract__fieldRow",
            FormField {
                id: "start-date", label: "Vertragsbeginn", input_type: "date",
                value: terms.start_date.clone(),
                on_change: move |value| draft.write().term_deadlines.start_date = value,
            }
            FormField {
                id: "end-date", label: "Vertragsende", input_type: "date",
                value: terms.end_date.clone(),
                on_change: move |value| draft.write().term_deadlines.end_date = value,
            }
        }
        FormField {
            id: "cancellation-deadline", label: "Spätester Kündigungstermin", input_type: "date",
            value: terms.deadline.clone().or_else(|| deadline.clone()).unwrap_or_default(),
            on_change: move |value: String| draft.write().term_deadlines.deadline = Some(value),
        }
        fieldset { class: "ContractForm__group",
            legend { "Kündigungsregel" }
            div { class: "CreateContract__fieldRow",
                FormField {
                    id: "rule-start-date", label: "Abweichender Beginn", input_type: "date",
                    value: terms.rule_start_date.clone(),
                    on_change: move |value| draft.write().term_deadlines.rule_start_date = value,
                }
                FormField {
                    id: "min-term", label: "Mindestlaufzeit (Monate)", inputmode: "numeric",
                    value: terms.minimum_term_months.clone(),
                    on_change: move |value| draft.write().term_deadlines.minimum_term_months = value,
                }
            }
            MultiInput {
                id: form_id.field("notice-period"),
                unit_id: form_id.field("notice-unit"),
                label: "Kündigungsfrist",
                unit_label: "Einheit der Kündigungsfrist",
                inputmode: "numeric",
                value: terms.notice_period_value.clone(),
                unit: match terms.notice_period_unit { NoticeUnit::Months => "months", NoticeUnit::Days => "days" },
                unit_options: vec![
                    SelectOption::new("months", NoticeUnit::Months.label()),
                    SelectOption::new("days", NoticeUnit::Days.label()),
                ],
                on_value_change: move |value| draft.write().term_deadlines.notice_period_value = value,
                on_unit_change: move |value| {
                    draft.write().term_deadlines.notice_period_unit = if value == "days" { NoticeUnit::Days } else { NoticeUnit::Months };
                },
            }
            div { class: "CreateContract__field",
                label { r#for: "{reference_id}", "Bezug der Kündigungsfrist" }
                Select {
                    id: "{reference_id}",
                    value: terms.notice_reference.clone(),
                    options: reference_options,
                    on_value_change: move |value| draft.write().term_deadlines.notice_reference = value,
                }
            }
            FormField {
                id: "auto-renew", label: "Automatische Verlängerung (Monate)", inputmode: "numeric",
                value: terms.auto_renew_months.clone(),
                on_change: move |value| draft.write().term_deadlines.auto_renew_months = value,
            }
        }
        if let Some(deadline) = deadline.filter(|date| terms.deadline.as_ref().is_some_and(|entered| entered != date)) {
            div { class: "CreateContract__deadlinePreview",
                span { "Berechneter Kündigungstermin" }
                strong { "{format_date(&deadline)}" }
            }
        }
    }
}
