mod components;
pub(crate) mod detail;
pub(crate) mod edit;
pub(crate) mod list;
mod mock;
pub(crate) mod store;

use crate::domain::Contract;

pub(crate) use components::format_amount;

pub(crate) fn monthly_euro_cents(contract: &Contract) -> u64 {
    contract
        .current_billing_term()
        .filter(|schedule| schedule.currency == "EUR")
        .map_or(0, |schedule| {
            schedule.billing_cycle.monthly_cents(schedule.amount_cents)
        })
}
