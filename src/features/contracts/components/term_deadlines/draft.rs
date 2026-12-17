use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::domain::{
    parse_date, ContractModel, DurationUnit, ManualDeadline, Status, TermDeadlines, TermDuration,
};

use super::super::{optional_date, optional_text};

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub(super) enum NoticeMode {
    #[default]
    Unknown,
    UntilEnd,
    Period,
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct DurationDraft {
    pub(super) value: String,
    pub(super) unit: DurationUnit,
}

impl From<Option<TermDuration>> for DurationDraft {
    fn from(value: Option<TermDuration>) -> Self {
        value.map_or_else(Self::default, |value| Self {
            value: value.value.to_string(),
            unit: value.unit,
        })
    }
}

impl DurationDraft {
    fn build(&self, message: &'static str) -> Result<Option<TermDuration>, &'static str> {
        optional_text(&self.value)
            .map(|value| {
                let value = value
                    .parse::<u16>()
                    .ok()
                    .filter(|value| *value > 0)
                    .ok_or(message)?;
                Ok(TermDuration::new(value, self.unit))
            })
            .transpose()
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub(in crate::features::contracts) struct TermDeadlinesDraft {
    pub(super) start_date: String,
    pub(super) model: ContractModel,
    pub(super) first_term: DurationDraft,
    pub(super) renewal: DurationDraft,
    pub(super) notice_mode: NoticeMode,
    pub(super) notice: DurationDraft,
    pub(super) end_date: String,
    pub(super) term_start_date: String,
    pub(super) manual_deadline: String,
    original: Option<TermDeadlines>,
}

impl From<&TermDeadlines> for TermDeadlinesDraft {
    fn from(terms: &TermDeadlines) -> Self {
        Self {
            start_date: terms.start_date.clone().unwrap_or_default(),
            model: terms.model.canonical(),
            first_term: terms.first_term.into(),
            renewal: terms.renewal_interval().into(),
            notice_mode: match terms.notice {
                Some(notice) if notice.value == 0 => NoticeMode::UntilEnd,
                Some(_) => NoticeMode::Period,
                None => NoticeMode::Unknown,
            },
            notice: terms.notice.filter(|notice| notice.value > 0).into(),
            end_date: terms.end_date.clone().unwrap_or_default(),
            term_start_date: terms.term_start_date.clone().unwrap_or_default(),
            manual_deadline: terms
                .manual_deadline
                .as_ref()
                .map(|manual| manual.date.clone())
                .unwrap_or_default(),
            original: Some(terms.clone()),
        }
    }
}

impl TermDeadlinesDraft {
    pub(super) fn select_model(&mut self, model: ContractModel, status: Status) {
        if self.model == model {
            return;
        }
        if model == ContractModel::Recurring {
            let month = Some(TermDuration::new(1, DurationUnit::Months));
            if self.first_term.value.trim().is_empty() {
                self.first_term = month.into();
            }
            if self.renewal.value.trim().is_empty() {
                self.renewal = month.into();
            }
            if self.notice_mode == NoticeMode::Unknown {
                self.notice_mode = NoticeMode::UntilEnd;
            }
        }
        if self.model == ContractModel::Fixed && matches!(status, Status::Active | Status::Pending)
        {
            self.end_date.clear();
        }
        self.model = model;
    }

    pub(super) fn renewal_draft(&self) -> DurationDraft {
        if self.model == ContractModel::MonthlySubscription {
            Some(TermDuration::new(1, DurationUnit::Months)).into()
        } else {
            self.renewal.clone()
        }
    }

    pub(in crate::features::contracts) fn build(
        &self,
        today: NaiveDate,
    ) -> Result<TermDeadlines, &'static str> {
        let start_date = optional_date(
            &self.start_date,
            "Bitte gib einen gültigen Vertragsbeginn ein.",
        )?;
        let end_date = optional_date(&self.end_date, "Bitte gib ein gültiges Vertragsende ein.")?;
        let term_start_date = optional_date(
            &self.term_start_date,
            "Bitte gib einen gültigen Laufzeitbeginn ein.",
        )?;
        if start_date
            .as_deref()
            .and_then(parse_date)
            .zip(end_date.as_deref().and_then(parse_date))
            .is_some_and(|(start, end)| start > end)
        {
            return Err("Das Vertragsende muss am oder nach dem Vertragsbeginn liegen.");
        }
        if term_start_date
            .as_deref()
            .and_then(parse_date)
            .zip(end_date.as_deref().and_then(parse_date))
            .is_some_and(|(start, end)| start > end)
        {
            return Err("Der Laufzeitbeginn muss vor oder am Vertragsende liegen.");
        }
        let first_term = if self.model.has_first_term() {
            self.first_term
                .build("Bitte gib eine gültige erste Laufzeit ein.")?
        } else {
            None
        };
        let renewal = if self.model.is_recurring() {
            self.renewal_draft()
                .build("Bitte gib eine gültige Verlängerung ein.")?
        } else {
            None
        };
        let notice = if self.model.has_first_term() {
            match self.notice_mode {
                NoticeMode::Unknown => None,
                NoticeMode::UntilEnd => Some(TermDuration::new(0, DurationUnit::Days)),
                NoticeMode::Period => Some(
                    self.notice
                        .build("Bitte gib eine gültige Kündigungsfrist ein.")?
                        .ok_or("Bitte gib die Dauer der Kündigungsfrist ein.")?,
                ),
            }
        } else {
            None
        };
        let mut terms = TermDeadlines {
            start_date,
            model: self.model.canonical(),
            first_term,
            renewal,
            notice,
            end_date,
            term_start_date,
            manual_deadline: None,
        };
        if let Some(date) = optional_date(
            &self.manual_deadline,
            "Bitte gib einen gültigen Kündigungstermin ein.",
        )? {
            let previous = self
                .original
                .as_ref()
                .filter(|original| {
                    original.model.canonical() == terms.model
                        && original.anchor() == terms.anchor()
                        && original.first_term == terms.first_term
                        && original.renewal_interval() == terms.renewal
                })
                .and_then(|original| original.manual_deadline.as_ref())
                .filter(|manual| manual.date == date);
            let period_end = match previous {
                Some(manual) => manual.period_end.clone(),
                None if terms.model.is_recurring() => terms
                    .calculate(today, Status::Active)
                    .current_period_end
                    .map(|end| end.to_string()),
                None => None,
            };
            if period_end
                .as_deref()
                .or(terms.end_date.as_deref())
                .and_then(parse_date)
                .zip(parse_date(&date))
                .is_some_and(|(end, deadline)| deadline > end)
            {
                return Err("Der Kündigungstermin muss spätestens am Ende der Laufzeit liegen.");
            }
            terms.manual_deadline = Some(ManualDeadline { date, period_end });
        }
        Ok(terms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recurring_contract_defaults_to_monthly() {
        let mut draft = TermDeadlinesDraft::default();
        draft.select_model(ContractModel::Recurring, Status::Active);
        let terms = draft.build(parse_date("2026-12-17").unwrap()).unwrap();
        let month = Some(TermDuration::new(1, DurationUnit::Months));
        assert_eq!(terms.model, ContractModel::Recurring);
        assert_eq!(terms.first_term, month);
        assert_eq!(terms.renewal, month);
        assert_eq!(terms.notice, Some(TermDuration::new(0, DurationUnit::Days)));
        assert_eq!(terms.default_reminders(Status::Active), &[3]);
        assert_eq!(ContractModel::ALL.len(), 4);
    }

    #[test]
    fn existing_monthly_subscription_is_editable_as_recurring_contract() {
        let original = TermDeadlines {
            model: ContractModel::MonthlySubscription,
            start_date: Some("2025-03-14".to_string()),
            first_term: Some(TermDuration::new(1, DurationUnit::Months)),
            notice: Some(TermDuration::new(0, DurationUnit::Days)),
            ..Default::default()
        };
        let today = parse_date("2026-12-17").unwrap();
        let draft = TermDeadlinesDraft::from(&original);
        let updated = draft.build(today).unwrap();
        assert_eq!(updated.model, ContractModel::Recurring);
        assert_eq!(
            updated.renewal,
            Some(TermDuration::new(1, DurationUnit::Months))
        );
        assert_eq!(
            updated.calculate(today, Status::Active),
            original.calculate(today, Status::Active)
        );
    }
}
