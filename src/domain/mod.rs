mod contract_terms;

pub use contract_terms::*;

use chrono::{Datelike, Months, NaiveDate};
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

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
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

    pub fn months(self) -> u32 {
        match self {
            Self::Monthly => 1,
            Self::Quarterly => 3,
            Self::SemiAnnual => 6,
            Self::Yearly => 12,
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

    pub fn monthly_cents(self, amount_cents: u64) -> u64 {
        amount_cents / u64::from(self.months())
    }

    pub fn next_payment_from(self, start: NaiveDate, today: NaiveDate) -> Option<NaiveDate> {
        if start >= today {
            return Some(start);
        }
        let elapsed =
            (today.year() - start.year()) * 12 + today.month() as i32 - start.month() as i32;
        let months = self.months();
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

    pub fn monthly_cost_cents(&self, today: NaiveDate) -> u64 {
        self.current_billing_term(today)
            .map(|term| term.billing_cycle.monthly_cents(term.amount_cents))
            .unwrap_or_default()
    }
}

pub fn format_euro(cents: u64) -> String {
    format!("€ {},{:02}", cents / 100, cents % 100)
}

pub fn format_date(value: &str) -> String {
    parse_date(value).map_or_else(|| value.to_string(), display_date)
}

pub fn is_valid_date(value: &str) -> bool {
    parse_date(value).is_some()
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
    use super::{format_date, format_euro, parse_date, BillingCycle};

    #[test]
    fn normalizes_billing_cycles_to_monthly_cents() {
        assert_eq!(BillingCycle::Quarterly.monthly_cents(3000), 1000);
        assert_eq!(BillingCycle::Yearly.monthly_cents(12000), 1000);
        assert_eq!(format_euro(12345), "€ 123,45");
        assert_eq!(format_date("2026-12-26"), "26.12.2026");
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
}
