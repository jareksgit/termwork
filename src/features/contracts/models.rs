use chrono::{Datelike, Days, Local, Months, NaiveDate};
use dioxus_i18n::t;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Pending,
    Active,
    Cancelled,
    Ended,
}

impl Status {
    pub const ALL: [Self; 4] = [Self::Pending, Self::Active, Self::Cancelled, Self::Ended];

    pub fn value(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Active => "active",
            Self::Cancelled => "cancelled",
            Self::Ended => "ended",
        }
    }

    pub fn from_value(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|status| status.value() == value)
    }

    pub fn label(self) -> String {
        match self {
            Self::Pending => t!("status-pending"),
            Self::Active => t!("status-active"),
            Self::Cancelled => t!("status-cancelled"),
            Self::Ended => t!("status-ended"),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BillingCycle {
    Monthly,
    Quarterly,
    SemiAnnual,
    Yearly,
    Weekly,
    EveryFourWeeks,
    EveryThirtyDays,
}

impl BillingCycle {
    pub fn label(self) -> String {
        match self {
            Self::Weekly => t!("billing-weekly"),
            Self::EveryFourWeeks => t!("billing-four-weeks"),
            Self::EveryThirtyDays => t!("billing-thirty-days"),
            Self::Monthly => t!("billing-monthly"),
            Self::Quarterly => t!("billing-quarterly"),
            Self::SemiAnnual => t!("billing-semiannual"),
            Self::Yearly => t!("billing-yearly"),
        }
    }

    pub fn months(self) -> Option<u32> {
        match self {
            Self::Weekly | Self::EveryFourWeeks | Self::EveryThirtyDays => None,
            Self::Monthly => Some(1),
            Self::Quarterly => Some(3),
            Self::SemiAnnual => Some(6),
            Self::Yearly => Some(12),
        }
    }

    pub fn fixed_days(self) -> Option<u64> {
        match self {
            Self::Weekly => Some(7),
            Self::EveryFourWeeks => Some(28),
            Self::EveryThirtyDays => Some(30),
            _ => None,
        }
    }

    pub fn from_months(months: u32) -> Option<Self> {
        match months {
            1 => Some(Self::Monthly),
            3 => Some(Self::Quarterly),
            6 => Some(Self::SemiAnnual),
            12 => Some(Self::Yearly),
            _ => None,
        }
    }

    pub fn monthly_cents(self, amount_cents: u64) -> u128 {
        let amount = u128::from(amount_cents);
        match self {
            Self::Weekly => amount * 52 / 12,
            Self::EveryFourWeeks => amount * 13 / 12,
            Self::EveryThirtyDays => amount * 365 / (30 * 12),
            Self::Monthly => amount,
            Self::Quarterly => amount / 3,
            Self::SemiAnnual => amount / 6,
            Self::Yearly => amount / 12,
        }
    }

    pub fn next_payment_from(self, start: NaiveDate, today: NaiveDate) -> Option<NaiveDate> {
        if start >= today {
            return Some(start);
        }
        if let Some(interval) = self.fixed_days() {
            let days = (today - start).num_days() as u64;
            return start.checked_add_days(Days::new(days.div_ceil(interval) * interval));
        }
        let elapsed =
            (today.year() - start.year()) * 12 + today.month() as i32 - start.month() as i32;
        let months = self.months()?;
        let elapsed = (elapsed as u32 / months) * months;
        let date = start.checked_add_months(Months::new(elapsed))?;
        if date < today {
            start.checked_add_months(Months::new(elapsed + months))
        } else {
            Some(date)
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum ReminderChannel {
    InApp,
    Email,
    Ics,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum DocumentType {
    Contract,
    Invoice,
    CancellationConfirmation,
    Other,
}

impl DocumentType {
    pub fn label(self) -> String {
        match self {
            Self::Contract => t!("document-contract"),
            Self::Invoice => t!("document-invoice"),
            Self::CancellationConfirmation => t!("document-cancellation"),
            Self::Other => t!("other"),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub color: String,
    pub is_system: bool,
    pub sort_order: u16,
    pub is_active: bool,
}

impl Category {
    pub fn display_name(&self) -> String {
        if !self.is_system {
            return self.name.clone();
        }
        let key = match self.id.as_str() {
            "energy" => "category-energy",
            "telecom" => "category-telecom",
            "insurance" => "category-insurance",
            "streaming" => "category-streaming",
            "housing" => "category-housing",
            "mobility" => "category-mobility",
            "finance" => "category-finance",
            "other" => "category-other",
            _ => return self.name.clone(),
        };
        t!(key)
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct BillingSchedule {
    pub id: String,
    pub contract_id: String,
    pub amount_cents: u64,
    pub currency: String,
    pub billing_cycle: BillingCycle,
    pub valid_from: Option<String>,
    pub change_reason: Option<String>,
    pub next_billing_date: Option<String>,
    pub payment_method: Option<String>,
}

impl BillingSchedule {
    pub fn start_date(&self) -> Option<NaiveDate> {
        self.valid_from.as_deref().and_then(parse_date)
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Document {
    pub id: String,
    pub contract_id: String,
    pub title: String,
    pub doc_type: DocumentType,
    pub file_path_or_key: String,
    pub mime_type: String,
    pub uploaded_at: String,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct ReminderRule {
    pub id: String,
    pub contract_id: String,
    pub days_before_deadline: u16,
    pub scheduled_date: Option<String>,
    pub channel: ReminderChannel,
    pub is_enabled: bool,
    pub last_triggered_at: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Basics {
    pub provider_name: String,
    pub category: Category,
    pub status: Status,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct BillingSchedules {
    pub billing_schedules: Vec<BillingSchedule>,
}

impl BillingSchedules {
    pub fn ordered(&self) -> Vec<&BillingSchedule> {
        let mut schedules: Vec<_> = self.billing_schedules.iter().collect();
        schedules.sort_by_key(|schedule| schedule.start_date());
        schedules
    }

    pub fn periods(&self) -> Vec<(&BillingSchedule, Option<NaiveDate>)> {
        let schedules = self.ordered();
        schedules
            .iter()
            .enumerate()
            .map(|(index, schedule)| {
                let end = schedules
                    .get(index + 1)
                    .and_then(|next| next.start_date())
                    .and_then(|date| date.pred_opt());
                (*schedule, end)
            })
            .collect()
    }

    pub fn current_at(&self, today: NaiveDate) -> Option<&BillingSchedule> {
        self.billing_schedules
            .iter()
            .filter(|schedule| schedule.start_date().is_none_or(|date| date <= today))
            .max_by_key(|schedule| schedule.start_date())
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Details {
    pub contract_number: Option<String>,
    pub customer_number: Option<String>,
    pub cancellation_url_or_email: Option<String>,
    pub notes: Option<String>,
    pub documents: Vec<Document>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct ReminderRules {
    pub uses_defaults: bool,
    pub reminder_rules: Vec<ReminderRule>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Contract {
    pub id: String,
    pub basics: Basics,
    pub term_deadlines: TermDeadlines,
    pub billing_schedules: BillingSchedules,
    pub details: Details,
    pub reminder_rules: ReminderRules,
}

impl Contract {
    pub fn current_billing_term(&self, today: NaiveDate) -> Option<&BillingSchedule> {
        self.billing_schedules.current_at(today)
    }
}

pub fn monthly_cents(contract: &Contract, today: NaiveDate, currency: &str) -> u128 {
    contract
        .current_billing_term(today)
        .filter(|schedule| schedule.currency == currency)
        .map_or(0, |schedule| {
            schedule.billing_cycle.monthly_cents(schedule.amount_cents)
        })
}

pub fn format_billing_amount(schedule: &BillingSchedule) -> String {
    format_amount(schedule.amount_cents, &schedule.currency)
}

pub(crate) fn currency_symbol(currency: &str) -> &str {
    match currency {
        "EUR" => "€",
        "USD" => "$",
        "GBP" => "£",
        _ => currency,
    }
}

pub fn format_amount(cents: impl Into<u128>, currency: &str) -> String {
    t!("currency-amount", amount: display_decimal_amount(cents), currency: currency_symbol(currency))
}

pub fn display_decimal_amount(cents: impl Into<u128>) -> String {
    let cents = cents.into();
    let integer = (cents / 100).to_string();
    let separator = t!("grouping-separator");
    let mut grouped = String::new();
    for (index, digit) in integer.chars().enumerate() {
        if index > 0 && (integer.len() - index) % 3 == 0 {
            grouped.push_str(&separator);
        }
        grouped.push(digit);
    }
    format!("{grouped}{}{:02}", t!("decimal-separator"), cents % 100)
}

pub fn format_decimal_amount(cents: impl Into<u128>) -> String {
    let cents = cents.into();
    format!("{},{:02}", cents / 100, cents % 100)
}

pub fn is_valid_date(value: &str) -> bool {
    parse_date(value).is_some()
}

pub fn categories() -> Vec<Category> {
    [
        ("energy", "Energie & Strom", "#eab308"),
        ("telecom", "Mobilfunk & Internet", "#0d9488"),
        ("insurance", "Versicherungen", "#2563eb"),
        ("streaming", "Streaming & Abos", "#8b5cf6"),
        ("housing", "Wohnen & Haushalt", "#e67e22"),
        ("mobility", "Mobilität", "#22a05b"),
        ("finance", "Finanzen & Bank", "#6366f1"),
        ("other", "Sonstiges", "#73736c"),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (slug, name, color))| Category {
        id: slug.to_string(),
        name: name.to_string(),
        slug: slug.to_string(),
        color: color.to_string(),
        is_system: true,
        sort_order: index as u16,
        is_active: true,
    })
    .collect()
}

pub fn category_for(category_id: &str) -> Option<Category> {
    categories()
        .into_iter()
        .find(|category| category.id == category_id)
}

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

    pub fn label(self) -> String {
        match self {
            Self::MonthlySubscription | Self::Recurring => t!("model-recurring"),
            Self::OpenEnded => t!("model-open"),
            Self::Fixed => t!("model-fixed"),
            Self::Unknown => t!("not-yet-known"),
        }
    }

    pub fn explanation(self) -> String {
        match self {
            Self::MonthlySubscription | Self::Recurring => t!("model-recurring-help"),
            Self::OpenEnded => t!("model-open-help"),
            Self::Fixed => t!("model-fixed-help"),
            Self::Unknown => t!("model-unknown-help"),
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

    pub fn label(self) -> String {
        match self {
            Self::Days => t!("days"),
            Self::Weeks => t!("weeks"),
            Self::Months => t!("months"),
            Self::Years => t!("years"),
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
        let key = match self.unit {
            DurationUnit::Days => "duration-days",
            DurationUnit::Weeks => "duration-weeks",
            DurationUnit::Months => "duration-months",
            DurationUnit::Years => "duration-years",
        };
        t!(key, count: self.value)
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
            Some(1) => t!("renewal-monthly"),
            Some(12) => t!("renewal-yearly"),
            _ => t!("renewal-every", duration: self.label()),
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
    pub fn label(self) -> String {
        match self {
            Self::Cancellation => t!("cancel-by"),
            Self::End => t!("contract-end"),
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
                t!("until-renewal")
            }
            Some(notice) if notice.value == 0 => t!("no-extra-notice"),
            Some(notice) => notice.label(),
            None => t!("unknown"),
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

pub fn days_remaining(date: NaiveDate, today: NaiveDate) -> String {
    match (date - today).num_days() {
        0 => t!("today"),
        count if count > 0 => t!("days-remaining", count: count),
        _ => t!("deadline-expired"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_billing_cycles_to_monthly_cents() {
        assert_eq!(BillingCycle::Weekly.monthly_cents(1200), 5200);
        assert_eq!(BillingCycle::EveryFourWeeks.monthly_cents(1200), 1300);
        assert_eq!(BillingCycle::EveryThirtyDays.monthly_cents(3600), 3650);
        assert_eq!(BillingCycle::Quarterly.monthly_cents(3000), 1000);
        assert_eq!(BillingCycle::Yearly.monthly_cents(12000), 1000);
        assert_eq!(format_decimal_amount(12345u64), "123,45");
    }

    #[test]
    fn weekly_payments_follow_seven_day_intervals() {
        let start = date("2026-12-29");
        assert_eq!(
            BillingCycle::Weekly.next_payment_from(start, date("2026-12-30")),
            Some(date("2027-01-05"))
        );
        assert_eq!(
            BillingCycle::Weekly.next_payment_from(start, date("2027-01-05")),
            Some(date("2027-01-05"))
        );
    }

    #[test]
    fn fixed_day_payments_cross_calendar_months() {
        let start = date("2027-01-30");
        assert_eq!(
            BillingCycle::EveryFourWeeks.next_payment_from(start, date("2027-02-01")),
            Some(date("2027-02-27"))
        );
        assert_eq!(
            BillingCycle::EveryThirtyDays.next_payment_from(start, date("2027-02-01")),
            Some(date("2027-03-01"))
        );
    }

    #[test]
    fn suggested_billing_dates_keep_the_original_day_of_month() {
        let start = parse_date("2025-01-31").unwrap();
        assert_eq!(
            BillingCycle::Monthly.next_payment_from(start, parse_date("2025-02-01").unwrap()),
            parse_date("2025-02-28")
        );
        assert_eq!(
            BillingCycle::Monthly.next_payment_from(start, parse_date("2025-03-01").unwrap()),
            parse_date("2025-03-31")
        );
        assert_eq!(
            BillingCycle::Monthly.next_payment_from(start, parse_date("2025-03-31").unwrap()),
            parse_date("2025-03-31")
        );
        assert_eq!(
            BillingCycle::Monthly.next_payment_from(start, parse_date("2025-01-01").unwrap()),
            Some(start)
        );
    }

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
