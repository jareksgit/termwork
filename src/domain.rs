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

    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "Geplant",
            Self::Active => "Aktiv",
            Self::Cancelled => "Gekündigt",
            Self::Ended => "Beendet",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum BillingCycle {
    Monthly,
    Quarterly,
    SemiAnnual,
    Yearly,
}

impl BillingCycle {
    pub fn label(self) -> &'static str {
        match self {
            Self::Monthly => "monatlich",
            Self::Quarterly => "vierteljährlich",
            Self::SemiAnnual => "halbjährlich",
            Self::Yearly => "jährlich",
        }
    }

    pub fn monthly_cents(self, amount_cents: u64) -> u64 {
        match self {
            Self::Monthly => amount_cents,
            Self::Quarterly => amount_cents / 3,
            Self::SemiAnnual => amount_cents / 6,
            Self::Yearly => amount_cents / 12,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum NoticeUnit {
    Days,
    Months,
}

impl NoticeUnit {
    pub fn label(self) -> &'static str {
        match self {
            Self::Days => "Tage",
            Self::Months => "Monate",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum ReminderChannel {
    InApp,
    Email,
    Ics,
}

impl ReminderChannel {
    pub fn label(self) -> &'static str {
        match self {
            Self::InApp => "In der App",
            Self::Email => "E-Mail",
            Self::Ics => "Kalender",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum DocumentType {
    Contract,
    Invoice,
    CancellationConfirmation,
    Other,
}

impl DocumentType {
    pub fn label(self) -> &'static str {
        match self {
            Self::Contract => "Vertrag",
            Self::Invoice => "Rechnung",
            Self::CancellationConfirmation => "Kündigungsbestätigung",
            Self::Other => "Sonstiges",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub icon: String,
    pub color: String,
    pub is_system: bool,
    pub sort_order: u16,
    pub is_active: bool,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct CancellationRule {
    pub contract_id: String,
    pub start_date: Option<String>,
    pub minimum_term_months: Option<u16>,
    pub notice_period_value: Option<u16>,
    pub notice_period_unit: NoticeUnit,
    pub notice_reference: String,
    pub auto_renew_months: Option<u16>,
    pub cancellation_deadline_cached: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct BillingSchedule {
    pub id: String,
    pub contract_id: String,
    pub amount_cents: u64,
    pub currency: String,
    pub billing_cycle: BillingCycle,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
    pub change_reason: Option<String>,
    pub next_billing_date: Option<String>,
    pub payment_method: Option<String>,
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
pub struct TermDeadlines {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub cancellation_deadline: Option<String>,
    pub cancellation_rule: CancellationRule,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct BillingSchedules {
    pub billing_schedules: Vec<BillingSchedule>,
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
    pub fn current_billing_term(&self) -> Option<&BillingSchedule> {
        self.billing_schedules
            .billing_schedules
            .iter()
            .filter(|term| term.valid_to.is_none())
            .max_by(|a, b| a.valid_from.cmp(&b.valid_from))
            .or_else(|| {
                self.billing_schedules
                    .billing_schedules
                    .iter()
                    .max_by(|a, b| a.valid_from.cmp(&b.valid_from))
            })
    }

    pub fn monthly_cost_cents(&self) -> u64 {
        self.current_billing_term()
            .map(|term| term.billing_cycle.monthly_cents(term.amount_cents))
            .unwrap_or_default()
    }
}

pub fn format_euro(cents: u64) -> String {
    format!("€ {},{:02}", cents / 100, cents % 100)
}

pub fn format_date(value: &str) -> String {
    match parse_date(value) {
        Some((year, month, day)) => format!("{day:02}.{month:02}.{year:04}"),
        None => value.to_string(),
    }
}

pub fn date_before(value: &str) -> Option<String> {
    let (year, month, day) = parse_date(value)?;
    let (year, month, day) = add_days(year, month, day, -1);
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

pub fn is_valid_date(value: &str) -> bool {
    parse_date(value).is_some()
}

pub fn cancellation_deadline(
    start_date: &str,
    minimum_term_months: u16,
    notice_period_value: u16,
    notice_period_unit: NoticeUnit,
) -> Option<String> {
    let (year, month, day) = parse_date(start_date)?;
    let contract_end = add_months(year, month, day, i32::from(minimum_term_months));
    let (year, month, day) = match notice_period_unit {
        NoticeUnit::Months => add_months(
            contract_end.0,
            contract_end.1,
            contract_end.2,
            -i32::from(notice_period_value),
        ),
        NoticeUnit::Days => add_days(
            contract_end.0,
            contract_end.1,
            contract_end.2,
            -i32::from(notice_period_value),
        ),
    };

    Some(format!("{year:04}-{month:02}-{day:02}"))
}

fn parse_date(value: &str) -> Option<(i32, u32, u32)> {
    let mut parts = value.split('-');
    let year = parts.next()?.parse::<i32>().ok()?;
    let month = parts.next()?.parse::<u32>().ok()?;
    let day = parts.next()?.parse::<u32>().ok()?;
    if parts.next().is_some()
        || !(1..=12).contains(&month)
        || day == 0
        || day > days_in_month(year, month)
    {
        return None;
    }
    Some((year, month, day))
}

fn add_months(year: i32, month: u32, day: u32, delta: i32) -> (i32, u32, u32) {
    let month_index = year * 12 + month as i32 - 1 + delta;
    let target_year = month_index.div_euclid(12);
    let target_month = month_index.rem_euclid(12) as u32 + 1;
    (
        target_year,
        target_month,
        day.min(days_in_month(target_year, target_month)),
    )
}

fn add_days(year: i32, month: u32, day: u32, delta: i32) -> (i32, u32, u32) {
    let mut date = (year, month, day);
    let step = delta.signum();
    for _ in 0..delta.unsigned_abs() {
        if step > 0 {
            if date.2 < days_in_month(date.0, date.1) {
                date.2 += 1;
            } else if date.1 == 12 {
                date = (date.0 + 1, 1, 1);
            } else {
                date = (date.0, date.1 + 1, 1);
            }
        } else if date.2 > 1 {
            date.2 -= 1;
        } else if date.1 == 1 {
            date = (date.0 - 1, 12, 31);
        } else {
            let previous_month = date.1 - 1;
            date = (
                date.0,
                previous_month,
                days_in_month(date.0, previous_month),
            );
        }
    }
    date
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

pub fn categories() -> Vec<Category> {
    [
        ("energy", "Energie & Strom", "⚡", "#eab308"),
        ("telecom", "Mobilfunk & Internet", "📶", "#0d9488"),
        ("insurance", "Versicherungen", "🛡️", "#2563eb"),
        ("streaming", "Streaming & Abos", "🎬", "#8b5cf6"),
        ("housing", "Wohnen & Haushalt", "🏠", "#e67e22"),
        ("mobility", "Mobilität", "🚗", "#22a05b"),
        ("finance", "Finanzen & Bank", "💳", "#6366f1"),
        ("other", "Sonstiges", "◦", "#73736c"),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (slug, name, icon, color))| Category {
        id: slug.to_string(),
        name: name.to_string(),
        slug: slug.to_string(),
        icon: icon.to_string(),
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

#[cfg(test)]
mod tests {
    use super::{
        cancellation_deadline, date_before, format_date, format_euro, BillingCycle, NoticeUnit,
    };

    #[test]
    fn computes_deadline_across_month_end_and_leap_year() {
        assert_eq!(
            cancellation_deadline("2024-02-29", 12, 1, NoticeUnit::Months),
            Some("2025-01-28".to_string())
        );
        assert_eq!(
            cancellation_deadline("2024-01-31", 1, 1, NoticeUnit::Days),
            Some("2024-02-28".to_string())
        );
    }

    #[test]
    fn rejects_invalid_start_dates() {
        assert_eq!(
            cancellation_deadline("2026-02-30", 12, 30, NoticeUnit::Days),
            None
        );
        assert_eq!(date_before("2026-02-30"), None);
    }

    #[test]
    fn computes_previous_date_across_leap_day() {
        assert_eq!(date_before("2024-03-01"), Some("2024-02-29".to_string()));
    }

    #[test]
    fn normalizes_billing_cycles_to_monthly_cents() {
        assert_eq!(BillingCycle::Quarterly.monthly_cents(3000), 1000);
        assert_eq!(BillingCycle::Yearly.monthly_cents(12000), 1000);
        assert_eq!(format_euro(12345), "€ 123,45");
        assert_eq!(format_date("2026-12-26"), "26.12.2026");
    }
}
