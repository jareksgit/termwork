use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    components::{Button, ButtonVariant, Select, SelectOption},
    domain::{format_date, ReminderChannel, ReminderRule, ReminderRules},
    features::contracts::edit::{ContractDraft, ContractFormId, ContractStep},
};

use super::{new_ids, ContractSectionHeading, FormField};

const CHANNELS: [(ReminderChannel, &str); 3] = [
    (ReminderChannel::InApp, "in_app"),
    (ReminderChannel::Email, "email"),
    (ReminderChannel::Ics, "ics"),
];

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub(in crate::features::contracts) struct ReminderRulesDraft(Option<Vec<ReminderRuleDraft>>);

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct ReminderRuleDraft {
    id: Option<String>,
    days_before_deadline: String,
    channel: ReminderChannel,
    is_enabled: bool,
    last_triggered_at: Option<String>,
}

impl ReminderRuleDraft {
    fn new(days: u16) -> Self {
        Self {
            id: None,
            days_before_deadline: days.to_string(),
            channel: ReminderChannel::InApp,
            is_enabled: true,
            last_triggered_at: None,
        }
    }
}

impl From<&ReminderRules> for ReminderRulesDraft {
    fn from(rules: &ReminderRules) -> Self {
        Self(Some(
            rules
                .reminder_rules
                .iter()
                .map(|rule| ReminderRuleDraft {
                    id: Some(rule.id.clone()),
                    days_before_deadline: rule.days_before_deadline.to_string(),
                    channel: rule.channel,
                    is_enabled: rule.is_enabled,
                    last_triggered_at: rule.last_triggered_at.clone(),
                })
                .collect(),
        ))
    }
}

fn default_rules(has_deadline: bool) -> Vec<ReminderRuleDraft> {
    if has_deadline {
        [30, 14, 3].map(ReminderRuleDraft::new).to_vec()
    } else {
        Vec::new()
    }
}

impl ReminderRulesDraft {
    pub(in crate::features::contracts) fn build(
        &self,
        id: &str,
        has_deadline: bool,
    ) -> Result<ReminderRules, &'static str> {
        let defaults;
        let rules = match &self.0 {
            Some(rules) => rules,
            None => {
                defaults = default_rules(has_deadline);
                &defaults
            }
        };
        let mut ids = new_ids(
            id,
            "reminder",
            rules.iter().filter_map(|rule| rule.id.as_deref()),
        );
        let mut reminder_rules = Vec::with_capacity(rules.len());
        for rule in rules {
            reminder_rules.push(ReminderRule {
                id: rule
                    .id
                    .clone()
                    .unwrap_or_else(|| ids.next().expect("Reminder rule ID available")),
                contract_id: id.to_string(),
                days_before_deadline: rule
                    .days_before_deadline
                    .trim()
                    .parse()
                    .map_err(|_| "Bitte gib einen gültigen Vorlauf in Tagen ein.")?,
                channel: rule.channel,
                is_enabled: rule.is_enabled,
                last_triggered_at: rule.last_triggered_at.clone(),
            });
        }
        Ok(ReminderRules { reminder_rules })
    }
}

#[component]
pub(in crate::features::contracts) fn SectionReminderRules(
    rules: ReminderRules,
    contract_id: String,
) -> Element {
    rsx! {
        section { class: "ContractSection",
            ContractSectionHeading { step: ContractStep::ReminderRules, contract_id }
            if rules.reminder_rules.is_empty() {
                p { "Keine Erinnerungen hinterlegt." }
            } else {
                ul { class: "ContractSection__list",
                    for rule in rules.reminder_rules {
                        li { key: "{rule.id}",
                            strong { "{rule.days_before_deadline} Tage vorher · {rule.channel.label()}" }
                            p { if rule.is_enabled { "Aktiv" } else { "Deaktiviert" } }
                            if let Some(last_triggered) = rule.last_triggered_at.as_deref() {
                                p { "Zuletzt ausgelöst am {format_date(last_triggered)}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub(in crate::features::contracts) fn FormReminderRules(
    mut draft: Signal<ContractDraft>,
) -> Element {
    let form_id = use_context::<ContractFormId>();
    let data = draft.read();
    let has_deadline = data.term_deadlines.has_deadline();
    let defaults;
    let rules = match &data.reminder_rules.0 {
        Some(rules) => rules,
        None => {
            defaults = default_rules(has_deadline);
            &defaults
        }
    };

    rsx! {
        for (index, rule) in rules.iter().enumerate() {
            {
                let channel_id = form_id.field(&format!("reminder-{index}-channel"));
                let channel = CHANNELS.iter().find(|(channel, _)| *channel == rule.channel).unwrap().1;

                rsx! {
                    fieldset { class: "ContractForm__group",
                        legend { "Erinnerung {index + 1}" }
                        div { class: "CreateContract__fieldRow",
                            FormField {
                                id: format!("reminder-{index}-days"), label: "Tage vor der Frist", inputmode: "numeric",
                                value: rule.days_before_deadline.clone(),
                                on_change: move |value| {
                                    draft.write().reminder_rules.0.get_or_insert_with(|| default_rules(has_deadline))[index]
                                        .days_before_deadline = value;
                                },
                            }
                            div { class: "CreateContract__field",
                                label { r#for: "{channel_id}", "Kanal" }
                                Select {
                                    id: "{channel_id}",
                                    value: channel,
                                    options: CHANNELS.map(|(channel, value)| SelectOption::new(value, channel.label())).to_vec(),
                                    on_value_change: move |value| {
                                        if let Some((channel, _)) = CHANNELS.into_iter().find(|(_, option)| *option == value) {
                                            draft.write().reminder_rules.0.get_or_insert_with(|| default_rules(has_deadline))[index]
                                                .channel = channel;
                                        }
                                    },
                                }
                            }
                        }
                        label { class: "ContractForm__checkbox",
                            input {
                                r#type: "checkbox",
                                checked: rule.is_enabled,
                                onchange: move |event| {
                                    draft.write().reminder_rules.0.get_or_insert_with(|| default_rules(has_deadline))[index]
                                        .is_enabled = event.checked();
                                },
                            }
                            "Erinnerung aktivieren"
                        }
                        if let Some(last_triggered) = rule.last_triggered_at.as_deref() {
                            p { "Zuletzt ausgelöst am {format_date(last_triggered)}" }
                        }
                        Button {
                            variant: ButtonVariant::Soft,
                            onclick: move |_| {
                                draft.write().reminder_rules.0.get_or_insert_with(|| default_rules(has_deadline)).remove(index);
                            },
                            "Erinnerung entfernen"
                        }
                    }
                }
            }
        }
        Button {
            variant: ButtonVariant::Soft,
            onclick: move |_| {
                draft.write().reminder_rules.0.get_or_insert_with(|| default_rules(has_deadline)).push(ReminderRuleDraft::new(30));
            },
            "Erinnerung hinzufügen"
        }
    }
}
