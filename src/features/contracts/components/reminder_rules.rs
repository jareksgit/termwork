use chrono::{Days, NaiveDate};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    components::{Button, ButtonIcon, ButtonVariant, Divider, Select, SelectOption},
    domain::{display_date, format_date, ReminderChannel, ReminderRule, ReminderRules, TermEvent},
    features::contracts::{
        edit::{ContractDraft, ContractFormId, ContractStep},
        store::ContractStore,
    },
};

use super::{new_ids, optional_date, ContractSectionHeading, FormField};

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
    scheduled_date: Option<String>,
    channel: ReminderChannel,
    is_enabled: bool,
    last_triggered_at: Option<String>,
}

impl ReminderRuleDraft {
    fn new(days: u16) -> Self {
        Self {
            id: None,
            days_before_deadline: days.to_string(),
            scheduled_date: None,
            channel: ReminderChannel::InApp,
            is_enabled: true,
            last_triggered_at: None,
        }
    }
}

impl From<&ReminderRules> for ReminderRulesDraft {
    fn from(rules: &ReminderRules) -> Self {
        if rules.uses_defaults {
            return Self::default();
        }
        Self(Some(
            rules
                .reminder_rules
                .iter()
                .map(|rule| ReminderRuleDraft {
                    id: Some(rule.id.clone()),
                    days_before_deadline: rule.days_before_deadline.to_string(),
                    scheduled_date: rule.scheduled_date.clone(),
                    channel: rule.channel,
                    is_enabled: rule.is_enabled,
                    last_triggered_at: rule.last_triggered_at.clone(),
                })
                .collect(),
        ))
    }
}

fn default_rules(days: &[u16]) -> Vec<ReminderRuleDraft> {
    days.iter().copied().map(ReminderRuleDraft::new).collect()
}

impl ReminderRulesDraft {
    pub(in crate::features::contracts) fn build(
        &self,
        id: &str,
        default_days: &[u16],
    ) -> Result<ReminderRules, &'static str> {
        let defaults;
        let rules = match &self.0 {
            Some(rules) => rules,
            None => {
                defaults = default_rules(default_days);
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
            let scheduled_date = match rule.scheduled_date.as_deref() {
                Some(date) => Some(
                    optional_date(date, "Bitte gib ein gültiges Erinnerungsdatum ein.")?
                        .ok_or("Bitte gib ein Erinnerungsdatum ein.")?,
                ),
                None => None,
            };
            let days_before_deadline = if scheduled_date.is_some() {
                0
            } else {
                rule.days_before_deadline
                    .trim()
                    .parse()
                    .map_err(|_| "Bitte gib einen gültigen Vorlauf in Tagen ein.")?
            };
            reminder_rules.push(ReminderRule {
                id: rule
                    .id
                    .clone()
                    .unwrap_or_else(|| ids.next().expect("Reminder rule ID available")),
                contract_id: id.to_string(),
                days_before_deadline,
                scheduled_date,
                channel: rule.channel,
                is_enabled: rule.is_enabled,
                last_triggered_at: rule.last_triggered_at.clone(),
            });
        }
        Ok(ReminderRules {
            uses_defaults: self.0.is_none(),
            reminder_rules,
        })
    }
}

#[component]
pub(in crate::features::contracts) fn SectionReminderRules(
    rules: ReminderRules,
    contract_id: String,
    event: Option<TermEvent>,
    today: NaiveDate,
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
                            if let Some(date) = rule.scheduled_date.as_deref() {
                                strong { "Am {format_date(date)} · {rule.channel.label()}" }
                            } else {
                                strong { "{rule.days_before_deadline} Tage vorher · {rule.channel.label()}" }
                                if let Some(event) = event {
                                    if let Some(date) = event.date.checked_sub_days(Days::new(u64::from(rule.days_before_deadline))) {
                                        p { "{event.kind.label()} {display_date(event.date)} · Erinnerung am {display_date(date)}" }
                                        if date < today { p { "Erinnerungsdatum liegt in der Vergangenheit." } }
                                    }
                                } else {
                                    p { "Ein konkreter Bezugstermin ist noch unbekannt." }
                                }
                            }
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
    let today = use_context::<ContractStore>().today();
    let data = draft.read();
    let terms = data.term_deadlines.build(today).ok();
    let status = data.basics.status();
    let default_days = terms
        .as_ref()
        .map(|terms| terms.default_reminders(status))
        .unwrap_or(&[]);
    let event = terms
        .as_ref()
        .and_then(|terms| terms.calculate(today, status).upcoming(today));
    let defaults;
    let rules = match &data.reminder_rules.0 {
        Some(rules) => rules,
        None => {
            defaults = default_rules(default_days);
            &defaults
        }
    };

    rsx! {
        if let Some(event) = event {
            p { class: "ContractForm__help", "{event.kind.label()} · {display_date(event.date)}. Deine Erinnerungen richten sich nach dem jeweils nächsten Termin." }
        } else {
            p { class: "ContractForm__help", "Du kannst eine individuelle Erinnerung an einem Datum deiner Wahl einrichten." }
        }
        for (index, rule) in rules.iter().enumerate() {
            Divider {}
            {
                let channel_id = form_id.field(&format!("reminder-{index}-channel"));
                let mode_id = form_id.field(&format!("reminder-{index}-mode"));
                let channel = CHANNELS.iter().find(|(channel, _)| *channel == rule.channel).unwrap().1;
                rsx! {
                    fieldset { class: "ContractForm__group",
                        legend { "Erinnerung {index + 1}" }
                        div { class: "CreateContract__field",
                            label { r#for: "{mode_id}", "Wann möchtest du erinnert werden?" }
                            Select {
                                id: "{mode_id}",
                                value: if rule.scheduled_date.is_some() { "date" } else { "relative" },
                                options: vec![SelectOption::new("relative", "Vor dem nächsten Termin"), SelectOption::new("date", "An einem bestimmten Datum")],
                                on_value_change: move |value: String| {
                                    draft.write().reminder_rules.0.get_or_insert_with(|| default_rules(default_days))[index].scheduled_date = (value == "date").then(String::new);
                                },
                            }
                        }
                        div { class: "CreateContract__fieldRow",
                            if let Some(date) = rule.scheduled_date.as_ref() {
                                FormField {
                                    id: format!("reminder-{index}-date"), label: "Erinnerungsdatum", input_type: "date",
                                    value: date.clone(),
                                    on_change: move |value| draft.write().reminder_rules.0.get_or_insert_with(|| default_rules(default_days))[index].scheduled_date = Some(value),
                                }
                            } else {
                                FormField {
                                    id: format!("reminder-{index}-days"), label: "Tage vor dem Termin", inputmode: "numeric",
                                    value: rule.days_before_deadline.clone(),
                                    on_change: move |value| draft.write().reminder_rules.0.get_or_insert_with(|| default_rules(default_days))[index].days_before_deadline = value,
                                }
                            }
                            div { class: "CreateContract__field",
                                label { r#for: "{channel_id}", "Kanal" }
                                Select {
                                    id: "{channel_id}", value: channel,
                                    options: CHANNELS.map(|(channel, value)| SelectOption::new(value, channel.label())).to_vec(),
                                    on_value_change: move |value| {
                                        if let Some((channel, _)) = CHANNELS.into_iter().find(|(_, option)| *option == value) {
                                            draft.write().reminder_rules.0.get_or_insert_with(|| default_rules(default_days))[index].channel = channel;
                                        }
                                    },
                                }
                            }
                        }
                        label { class: "ContractForm__checkbox",
                            input {
                                r#type: "checkbox", checked: rule.is_enabled,
                                onchange: move |event| draft.write().reminder_rules.0.get_or_insert_with(|| default_rules(default_days))[index].is_enabled = event.checked(),
                            }
                            "Erinnerung aktivieren"
                        }
                        if let Some(last_triggered) = rule.last_triggered_at.as_deref() {
                            p { "Zuletzt ausgelöst am {format_date(last_triggered)}" }
                        }
                        Button {
                            variant: ButtonVariant::IconText(ButtonIcon::Trash),
                            onclick: move |_| { draft.write().reminder_rules.0.get_or_insert_with(|| default_rules(default_days)).remove(index); },
                            "Erinnerung entfernen"
                        }
                    }
                }
            }
        }
        if data.reminder_rules.0.is_some() {
            Button {
                variant: ButtonVariant::Soft,
                onclick: move |_| draft.write().reminder_rules.0 = None,
                "Standard-Erinnerungen verwenden"
            }
        }
        Divider {}
        Button {
            variant: ButtonVariant::IconText(ButtonIcon::Plus),
            onclick: move |_| {
                let mut rule = ReminderRuleDraft::new(if default_days == [3] { 3 } else { 14 });
                if event.is_none() { rule.scheduled_date = Some(String::new()); }
                draft.write().reminder_rules.0.get_or_insert_with(|| default_rules(default_days)).push(rule);
            },
            "Erinnerung hinzufügen"
        }
    }
}
