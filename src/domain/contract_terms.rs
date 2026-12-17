use chrono::{Datelike, Days, Local, Months, NaiveDate};
use serde::{Deserialize, Serialize};

use super::Status;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContractModel {
    // Read existing monthly subscriptions as recurring contracts with a monthly interval.
    MonthlySubscription,
    Recurring,
    OpenEnded,
    Fixed,
    #[default]
    Unknown,
}

impl ContractModel {
    pub const ALL: [Self; 4] = [Self::Recurring, Self::OpenEnded, Self::Fixed, Self::Unknown];

    pub fn value(self) -> &'static str {
        match self {
            Self::MonthlySubscription | Self::Recurring => "recurring",
            Self::OpenEnded => "open-ended",
            Self::Fixed => "fixed",
            Self::Unknown => "unknown",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::MonthlySubscription | Self::Recurring => "Regelmäßige Verlängerung",
            Self::OpenEnded => "Unbefristeter Vertrag",
            Self::Fixed => "Befristeter Vertrag",
            Self::Unknown => "Noch unbekannt",
        }
    }

    pub fn explanation(self) -> &'static str {
        match self {
            Self::MonthlySubscription | Self::Recurring => "Verlängert sich automatisch nach der gewählten Laufzeit, zum Beispiel monatlich oder jährlich.",
            Self::OpenEnded => "Läuft weiter, bis du kündigst.",
            Self::Fixed => "Endet automatisch zu einem bestimmten Datum.",
            Self::Unknown => "Du kannst die Vertragsbedingungen später ergänzen.",
        }
    }

    pub fn canonical(self) -> Self {
        if self.is_recurring() {
            Self::Recurring
        } else {
            self
        }
    }

    pub fn is_recurring(self) -> bool {
        matches!(self, Self::MonthlySubscription | Self::Recurring)
    }

    pub fn has_first_term(self) -> bool {
        self.is_recurring() || self == Self::OpenEnded
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DurationUnit {
    Days,
    Weeks,
    #[default]
    Months,
    Years,
}

impl DurationUnit {
    pub const ALL: [Self; 4] = [Self::Days, Self::Weeks, Self::Months, Self::Years];
    pub const TERM_UNITS: [Self; 2] = [Self::Months, Self::Years];

    pub fn value(self) -> &'static str {
        match self {
            Self::Days => "days",
            Self::Weeks => "weeks",
            Self::Months => "months",
            Self::Years => "years",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Days => "Tage",
            Self::Weeks => "Wochen",
            Self::Months => "Monate",
            Self::Years => "Jahre",
        }
    }

    fn singular(self) -> &'static str {
        match self {
            Self::Days => "Tag",
            Self::Weeks => "Woche",
            Self::Months => "Monat",
            Self::Years => "Jahr",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TermDuration {
    pub value: u16,
    pub unit: DurationUnit,
}

impl TermDuration {
    pub const fn new(value: u16, unit: DurationUnit) -> Self {
        Self { value, unit }
    }

    pub fn label(self) -> String {
        let unit = if self.value == 1 {
            self.unit.singular()
        } else {
            self.unit.label()
        };
        format!("{} {unit}", self.value)
    }

    pub fn months(self) -> Option<u32> {
        match self.unit {
            DurationUnit::Months => Some(u32::from(self.value)),
            DurationUnit::Years => Some(u32::from(self.value) * 12),
            _ => None,
        }
    }

    pub fn renewal_label(self) -> String {
        match self.months() {
            Some(1) => "Monatlich".to_string(),
            Some(12) => "Jährlich".to_string(),
            _ => format!("Alle {}", self.label()),
        }
    }

    fn shift(self, date: NaiveDate, forward: bool) -> Option<NaiveDate> {
        if let Some(months) = self.months() {
            return if forward {
                date.checked_add_months(Months::new(months))
            } else {
                date.checked_sub_months(Months::new(months))
            };
        }
        let days = u64::from(self.value)
            * if self.unit == DurationUnit::Weeks {
                7
            } else {
                1
            };
        if forward {
            date.checked_add_days(Days::new(days))
        } else {
            date.checked_sub_days(Days::new(days))
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManualDeadline {
    pub date: String,
    // A one-time override for this particular period of a recurring contract.
    pub period_end: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TermDeadlines {
    pub start_date: Option<String>,
    pub model: ContractModel,
    pub first_term: Option<TermDuration>,
    pub renewal: Option<TermDuration>,
    pub notice: Option<TermDuration>,
    pub end_date: Option<String>,
    pub term_start_date: Option<String>,
    pub manual_deadline: Option<ManualDeadline>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TermEventKind {
    Cancellation,
    End,
}

impl TermEventKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Cancellation => "Kündigen bis",
            Self::End => "Vertragsende",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TermEvent {
    pub date: NaiveDate,
    pub kind: TermEventKind,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContractDates {
    pub first_end: Option<NaiveDate>,
    pub current_period_start: Option<NaiveDate>,
    pub current_period_end: Option<NaiveDate>,
    pub next_renewal: Option<NaiveDate>,
    pub earliest_end: Option<NaiveDate>,
    pub deadline: Option<NaiveDate>,
    pub final_end: Option<NaiveDate>,
    pub manual: bool,
    pub events_enabled: bool,
}

impl ContractDates {
    pub fn upcoming(self, today: NaiveDate) -> Option<TermEvent> {
        if !self.events_enabled {
            return None;
        }
        if let Some(date) = self.deadline.filter(|date| *date >= today) {
            return Some(TermEvent {
                date,
                kind: TermEventKind::Cancellation,
            });
        }
        self.final_end
            .filter(|date| *date >= today)
            .map(|date| TermEvent {
                date,
                kind: TermEventKind::End,
            })
    }
}

impl TermDeadlines {
    pub fn renewal_interval(&self) -> Option<TermDuration> {
        match self.model {
            ContractModel::MonthlySubscription => Some(TermDuration::new(1, DurationUnit::Months)),
            ContractModel::Recurring => self.renewal,
            _ => None,
        }
    }

    pub fn anchor(&self) -> Option<NaiveDate> {
        self.term_start_date
            .as_deref()
            .or(self.start_date.as_deref())
            .and_then(parse_date)
    }

    pub fn first_end(&self) -> Option<NaiveDate> {
        self.first_term?.shift(self.anchor()?, true)?.pred_opt()
    }

    pub fn notice_label(&self) -> String {
        match self.notice {
            Some(notice) if notice.value == 0 && self.model.is_recurring() => {
                "Bis zur nächsten Verlängerung".to_string()
            }
            Some(notice) if notice.value == 0 => "Ohne zusätzliche Frist".to_string(),
            Some(notice) => notice.label(),
            None => "Unbekannt".to_string(),
        }
    }

    pub fn calculate(&self, today: NaiveDate, status: Status) -> ContractDates {
        let mut dates = ContractDates {
            first_end: self.first_end(),
            final_end: self.end_date.as_deref().and_then(parse_date),
            events_enabled: status != Status::Ended,
            ..Default::default()
        };
        if status == Status::Ended {
            return dates;
        }
        if status == Status::Cancelled
            || dates.final_end.is_some()
            || self.model == ContractModel::Fixed
        {
            dates.earliest_end = dates.final_end;
            if status != Status::Cancelled && self.model == ContractModel::Fixed {
                dates.deadline = self
                    .manual_deadline
                    .as_ref()
                    .and_then(|manual| parse_date(&manual.date));
                dates.manual = dates.deadline.is_some();
            }
            return dates;
        }
        if self.model.is_recurring() {
            self.calculate_recurring(today, &mut dates);
        } else if self.model == ContractModel::OpenEnded {
            if let (Some(anchor), Some(notice)) = (
                self.anchor()
                    .or_else(|| self.first_term.is_none().then_some(today)),
                self.notice,
            ) {
                let earliest = notice.shift(today.max(anchor), true);
                dates.earliest_end = earliest.map(|end| end.max(dates.first_end.unwrap_or(anchor)));
                if let Some(first_end) = dates.first_end.filter(|end| *end >= today) {
                    dates.deadline = notice
                        .shift(first_end, false)
                        .filter(|deadline| *deadline >= today);
                }
            }
        }
        // A standalone known deadline can also be recorded before all conditions are known.
        if let Some(manual) = self
            .manual_deadline
            .as_ref()
            .filter(|manual| manual.period_end.is_none())
        {
            if let Some(date) = parse_date(&manual.date) {
                if !self.model.is_recurring() || date >= today || dates.deadline.is_none() {
                    dates.deadline = Some(date);
                    dates.manual = true;
                }
            }
        }
        dates
    }

    fn calculate_recurring(&self, today: NaiveDate, dates: &mut ContractDates) {
        let (Some(anchor), Some(first), Some(interval)) = (
            self.anchor(),
            self.first_term.and_then(TermDuration::months),
            self.renewal_interval().and_then(TermDuration::months),
        ) else {
            return;
        };
        if first == 0 || interval == 0 {
            return;
        }
        let boundary = |index: u32| {
            anchor.checked_add_months(Months::new(
                first.checked_add(index.checked_mul(interval)?)?,
            ))
        };
        // Always calculate from the original anchor, including when a shorter month clips its day.
        let elapsed =
            (today.year() - anchor.year()) * 12 + today.month() as i32 - anchor.month() as i32;
        let mut index = (elapsed.max(0) as u32).saturating_sub(first) / interval;
        if boundary(index).is_some_and(|date| date <= today) {
            index += 1;
        }
        let Some(next) = boundary(index) else {
            return;
        };
        dates.current_period_start = if index == 0 {
            Some(anchor)
        } else {
            boundary(index - 1)
        };
        dates.current_period_end = next.pred_opt();
        dates.next_renewal = Some(next);
        let manual = self.manual_deadline.as_ref().and_then(|manual| {
            Some((
                parse_date(manual.period_end.as_deref()?)?,
                parse_date(&manual.date)?,
            ))
        });
        // Once the deadline for a period has passed, find the earliest still cancellable period.
        while let Some(end) = boundary(index).and_then(|date| date.pred_opt()) {
            let is_manual = manual.is_some_and(|(period_end, _)| period_end == end);
            let deadline = if is_manual {
                manual.map(|(_, date)| date)
            } else {
                self.notice.and_then(|notice| notice.shift(end, false))
            };
            let Some(deadline) = deadline else {
                break;
            };
            if deadline >= today {
                dates.deadline = Some(deadline);
                dates.earliest_end = Some(end);
                dates.manual = is_manual;
                break;
            }
            index += 1;
        }
    }

    pub fn default_reminders(&self, status: Status) -> &'static [u16] {
        if status == Status::Ended {
            return &[];
        }
        if self.end_date.is_some() || self.model == ContractModel::Fixed {
            return &[14];
        }
        if status == Status::Cancelled {
            return &[];
        }
        match self.model {
            model
                if model.is_recurring()
                    && self.renewal_interval().and_then(TermDuration::months) == Some(1) =>
            {
                &[3]
            }
            model
                if model.is_recurring()
                    && (self.notice.is_some() || self.manual_deadline.is_some()) =>
            {
                &[30, 14, 3]
            }
            _ if self.manual_deadline.is_some() => &[3],
            _ => &[],
        }
    }
}

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

pub fn parse_date(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .ok()
        .filter(|date| (1..=9999).contains(&date.year()))
}

pub fn display_date(date: NaiveDate) -> String {
    date.format("%d.%m.%Y").to_string()
}

pub fn days_remaining(date: NaiveDate, today: NaiveDate) -> String {
    match (date - today).num_days() {
        0 => "Heute".to_string(),
        1 => "Noch 1 Tag".to_string(),
        n if n > 1 => format!("Noch {n} Tage"),
        _ => "Termin verstrichen".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(value: &str) -> NaiveDate {
        parse_date(value).unwrap()
    }

    fn monthly(start: &str) -> TermDeadlines {
        TermDeadlines {
            start_date: Some(start.to_string()),
            model: ContractModel::Recurring,
            renewal: Some(TermDuration::new(1, DurationUnit::Months)),
            first_term: Some(TermDuration::new(1, DurationUnit::Months)),
            notice: Some(TermDuration::new(0, DurationUnit::Days)),
            ..Default::default()
        }
    }

    #[test]
    fn subscription_renews_monthly_from_original_start() {
        let contract = monthly("2025-03-14");
        let dates = contract.calculate(date("2026-12-17"), Status::Active);
        assert_eq!(dates.first_end, Some(date("2025-04-13")));
        assert_eq!(dates.current_period_start, Some(date("2026-12-14")));
        assert_eq!(dates.next_renewal, Some(date("2027-01-14")));
        assert_eq!(dates.deadline, Some(date("2027-01-13")));
        assert_eq!(dates.earliest_end, dates.deadline);
        assert_eq!(
            contract
                .calculate(date("2027-01-13"), Status::Active)
                .deadline,
            Some(date("2027-01-13"))
        );
        assert_eq!(
            contract
                .calculate(date("2027-01-14"), Status::Active)
                .deadline,
            Some(date("2027-02-13"))
        );
    }

    #[test]
    fn missed_annual_deadline_advances_possible_end_but_not_next_renewal() {
        let contract = TermDeadlines {
            model: ContractModel::Recurring,
            first_term: Some(TermDuration::new(1, DurationUnit::Years)),
            renewal: Some(TermDuration::new(1, DurationUnit::Years)),
            notice: Some(TermDuration::new(1, DurationUnit::Months)),
            ..monthly("2025-03-14")
        };
        let dates = contract.calculate(date("2026-12-17"), Status::Active);
        assert_eq!(dates.deadline, Some(date("2027-02-13")));
        assert_eq!(dates.earliest_end, Some(date("2027-03-13")));
        let missed = contract.calculate(date("2027-02-14"), Status::Active);
        assert_eq!(missed.next_renewal, Some(date("2027-03-14")));
        assert_eq!(missed.deadline, Some(date("2028-02-13")));
        assert_eq!(missed.earliest_end, Some(date("2028-03-13")));
    }

    #[test]
    fn month_end_does_not_drift_after_february() {
        let contract = monthly("2024-01-31");
        assert_eq!(
            contract
                .calculate(date("2024-02-28"), Status::Active)
                .next_renewal,
            Some(date("2024-02-29"))
        );
        assert_eq!(
            contract
                .calculate(date("2024-02-29"), Status::Active)
                .next_renewal,
            Some(date("2024-03-31"))
        );
        let contract = monthly("2025-01-31");
        assert_eq!(
            contract
                .calculate(date("2025-02-27"), Status::Active)
                .deadline,
            Some(date("2025-02-27"))
        );
        assert_eq!(
            contract
                .calculate(date("2025-02-28"), Status::Active)
                .next_renewal,
            Some(date("2025-03-31"))
        );
    }

    #[test]
    fn flexible_contract_observes_first_term_and_notice() {
        let contract = TermDeadlines {
            model: ContractModel::OpenEnded,
            first_term: Some(TermDuration::new(12, DurationUnit::Months)),
            notice: Some(TermDuration::new(1, DurationUnit::Months)),
            ..monthly("2025-03-14")
        };
        let before = contract.calculate(date("2025-12-17"), Status::Active);
        assert_eq!(before.earliest_end, Some(date("2026-03-13")));
        assert_eq!(before.deadline, Some(date("2026-02-13")));
        let after = contract.calculate(date("2026-12-17"), Status::Active);
        assert_eq!(after.earliest_end, Some(date("2027-01-17")));
        assert_eq!(after.deadline, None);
        assert_eq!(after.next_renewal, None);
        assert_eq!(
            contract
                .calculate(date("2026-02-14"), Status::Active)
                .earliest_end,
            Some(date("2026-03-14"))
        );
    }

    #[test]
    fn fixed_unknown_cancelled_and_ended_have_correct_events() {
        let today = date("2026-12-17");
        let contract = TermDeadlines {
            model: ContractModel::Fixed,
            end_date: Some("2027-03-13".to_string()),
            ..Default::default()
        };
        assert_eq!(
            contract.calculate(today, Status::Active).upcoming(today),
            Some(TermEvent {
                date: date("2027-03-13"),
                kind: TermEventKind::End
            })
        );
        assert_eq!(
            contract.calculate(today, Status::Ended).upcoming(today),
            None
        );
        assert_eq!(
            TermDeadlines::default()
                .calculate(today, Status::Active)
                .upcoming(today),
            None
        );
        let contract = monthly("2025-03-14");
        assert_eq!(
            contract.calculate(today, Status::Cancelled).upcoming(today),
            None
        );
        assert_eq!(contract.calculate(today, Status::Ended).next_renewal, None);
    }

    #[test]
    fn one_time_override_expires_and_next_period_uses_normal_notice() {
        let contract = TermDeadlines {
            manual_deadline: Some(ManualDeadline {
                date: "2027-01-10".to_string(),
                period_end: Some("2027-01-13".to_string()),
            }),
            ..monthly("2025-03-14")
        };
        assert_eq!(
            contract
                .calculate(date("2027-01-10"), Status::Active)
                .deadline,
            Some(date("2027-01-10"))
        );
        let dates = contract.calculate(date("2027-01-11"), Status::Active);
        assert_eq!(dates.next_renewal, Some(date("2027-01-14")));
        assert_eq!(dates.deadline, Some(date("2027-02-13")));
        assert!(!dates.manual);
    }

    #[test]
    fn weeks_notice_and_alternate_start_are_used() {
        let contract = TermDeadlines {
            term_start_date: Some("2025-03-20".to_string()),
            notice: Some(TermDuration::new(1, DurationUnit::Weeks)),
            ..monthly("2025-03-14")
        };
        let dates = contract.calculate(date("2026-12-17"), Status::Active);
        assert_eq!(dates.next_renewal, Some(date("2026-12-20")));
        assert_eq!(dates.deadline, Some(date("2027-01-12")));
        assert_eq!(dates.earliest_end, Some(date("2027-01-19")));
        assert!(parse_date("2026-02-30").is_none());
    }
}
