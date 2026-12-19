use chrono::NaiveDate;
use dioxus::prelude::*;

use crate::{
    components::{Badge, BadgeVariant},
    features::contracts::models::days_remaining,
};

#[component]
pub(in crate::features::contracts) fn DeadlineBadge(date: NaiveDate, today: NaiveDate) -> Element {
    let variant = match (date - today).num_days() {
        0..=7 => BadgeVariant::Danger,
        8..=30 => BadgeVariant::Warning,
        _ => BadgeVariant::Neutral,
    };

    rsx! {
        Badge { variant, label: rsx! { "{days_remaining(date, today)}" } }
    }
}
