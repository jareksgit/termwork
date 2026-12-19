use chrono::NaiveDate;
use dioxus::prelude::*;
use dioxus_i18n::t;
use serde::{Deserialize, Serialize};

use crate::{
    components::{Button, ButtonVariant},
    features::contracts::models::{Contract, ReminderRules},
};

use super::super::components::{
    BasicsDraft, BillingSchedulesDraft, DetailsDraft, TermDeadlinesDraft,
};

#[derive(Clone, Copy, PartialEq)]
pub(in crate::features::contracts) enum ContractFormId {
    New,
    Edit,
}

impl ContractFormId {
    pub(super) const fn form(self) -> &'static str {
        match self {
            Self::New => "new-contract-form",
            Self::Edit => "edit-contract-form",
        }
    }

    pub(in crate::features::contracts) fn field(self, name: &str) -> String {
        match self {
            Self::New => format!("new-contract-{name}"),
            Self::Edit => format!("edit-contract-{name}"),
        }
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct ContractDraft {
    pub(in crate::features::contracts) basics: BasicsDraft,
    pub(in crate::features::contracts) term_deadlines: TermDeadlinesDraft,
    pub(in crate::features::contracts) billing_schedules: BillingSchedulesDraft,
    pub(in crate::features::contracts) details: DetailsDraft,
    #[serde(skip)]
    reminder_rules: Option<ReminderRules>,
}

impl From<&Contract> for ContractDraft {
    fn from(contract: &Contract) -> Self {
        Self {
            basics: (&contract.basics).into(),
            term_deadlines: (&contract.term_deadlines).into(),
            billing_schedules: (&contract.billing_schedules).into(),
            details: (&contract.details).into(),
            reminder_rules: Some(contract.reminder_rules.clone()),
        }
    }
}

impl ContractDraft {
    pub(crate) fn is_dirty(&self) -> bool {
        self != &Self::default()
    }

    pub(super) fn payment_method(&self) -> &str {
        self.billing_schedules.payment_method()
    }

    pub(super) fn build(
        &self,
        id: String,
        today: NaiveDate,
    ) -> Result<Contract, (ContractStep, &'static str)> {
        let basics = self
            .basics
            .build()
            .map_err(|message| (ContractStep::Basics, message))?;
        let term_deadlines = self
            .term_deadlines
            .build(today)
            .map_err(|message| (ContractStep::TermDeadlines, message))?;
        let billing_schedules = self
            .billing_schedules
            .build(&id, &term_deadlines, today)
            .map_err(|message| (ContractStep::BillingSchedules, message))?;
        let details = self
            .details
            .build(&id)
            .map_err(|message| (ContractStep::Details, message))?;
        let reminder_rules = self
            .reminder_rules
            .clone()
            .unwrap_or_else(|| ReminderRules {
                uses_defaults: false,
                reminder_rules: Vec::new(),
            });

        Ok(Contract {
            id,
            basics,
            term_deadlines,
            billing_schedules,
            details,
            reminder_rules,
        })
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(in crate::features::contracts) enum ContractStep {
    #[default]
    Basics,
    BillingSchedules,
    TermDeadlines,
    Details,
}

impl ContractStep {
    pub(in crate::features::contracts) const ALL: [Self; 4] = [
        Self::Basics,
        Self::BillingSchedules,
        Self::TermDeadlines,
        Self::Details,
    ];

    pub(in crate::features::contracts) fn query_value(self) -> &'static str {
        match self {
            Self::Basics => "basics",
            Self::TermDeadlines => "term-deadlines",
            Self::BillingSchedules => "billing-schedules",
            Self::Details => "details",
        }
    }

    pub(super) fn from_query(section: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|step| step.query_value() == section)
    }

    pub(super) fn previous(self) -> Option<Self> {
        (self as usize).checked_sub(1).map(|index| Self::ALL[index])
    }

    fn next(self) -> Option<Self> {
        Self::ALL.get(self as usize + 1).copied()
    }

    pub(in crate::features::contracts) fn label(self) -> String {
        match self {
            Self::Basics => t!("basics"),
            Self::TermDeadlines => t!("terms"),
            Self::BillingSchedules => t!("costs"),
            Self::Details => t!("contract-details"),
        }
    }
}

#[component]
pub(super) fn ContractFormActions(
    mut step: Signal<ContractStep>,
    on_cancel: EventHandler<()>,
) -> Element {
    let current_step = step();
    let next_step = current_step.next();

    rsx! {
        div { class: if current_step == ContractStep::Basics { "Dialog__actions CreateContract__actions--basics" } else { "Dialog__actions" },
            if let Some(previous) = current_step.previous() {
                Button {
                    variant: ButtonVariant::Soft,
                    onclick: move |_| step.set(previous),
                    {t!("back")}
                }
            } else {
                Button {
                    variant: ButtonVariant::Soft,
                    onclick: move |_| on_cancel.call(()),
                    {t!("cancel")}
                }
            }
            if let Some(next) = next_step {
                Button {
                    variant: ButtonVariant::Soft,
                    onclick: move |_| step.set(next),
                    {t!("next")}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ContractDraft;
    use crate::features::contracts::mock::seed_contracts;

    #[test]
    fn saving_an_unchanged_draft_preserves_seed_contracts() {
        for original in seed_contracts() {
            let saved = ContractDraft::from(&original).build(
                original.id.clone(),
                crate::features::contracts::models::today(),
            );
            assert!(
                saved.is_ok_and(|saved| saved == original),
                "{}",
                original.id
            );
        }
    }
}
