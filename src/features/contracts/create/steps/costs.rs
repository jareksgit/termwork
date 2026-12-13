use dioxus::prelude::*;

use crate::{
    components::{Disclosure, Input, Select, SelectOption},
    features::contracts::create::CreateContractDraft,
};

#[component]
pub(crate) fn Costs(mut draft: Signal<CreateContractDraft>) -> Element {
    rsx! {
        div { class: "CreateContract__fieldRow",
            div { class: "CreateContract__field",
                label { r#for: "new-contract-amount", "Betrag (€)" }
                Input {
                    id: "new-contract-amount",
                    inputmode: "decimal",
                    placeholder: "19,99",
                    value: draft.read().amount.clone(),
                    on_value_change: move |value| draft.write().amount = value,
                }
            }
            div { class: "CreateContract__field",
                label { r#for: "new-contract-billing-cycle", "Zahlungsintervall" }
                Select {
                    id: "new-contract-billing-cycle",
                    value: draft.read().billing_cycle.clone(),
                    options: vec![
                        SelectOption::new("monthly", "Monatlich"),
                        SelectOption::new("quarterly", "Vierteljährlich"),
                        SelectOption::new("semi_annual", "Halbjährlich"),
                        SelectOption::new("yearly", "Jährlich"),
                    ],
                    on_value_change: move |value| draft.write().billing_cycle = value,
                }
            }
        }
        Disclosure {
            label: "Abweichender Preis nach Aktionszeitraum",
            expanded: draft.read().show_promo,
            on_toggle: move |expanded| draft.write().show_promo = expanded,
            div { class: "CreateContract__fieldRow",
                div { class: "CreateContract__field",
                    label { r#for: "new-contract-promo-amount", "Folgepreis (€)" }
                    Input {
                        id: "new-contract-promo-amount",
                        inputmode: "decimal",
                        placeholder: "44,99",
                        value: draft.read().promo_amount.clone(),
                        on_value_change: move |value| draft.write().promo_amount = value,
                    }
                }
                div { class: "CreateContract__field",
                    label { r#for: "new-contract-promo-date", "Gültig ab Datum" }
                    Input {
                        id: "new-contract-promo-date",
                        r#type: "date",
                        value: draft.read().promo_date.clone(),
                        on_value_change: move |value| draft.write().promo_date = value,
                    }
                }
            }
        }
    }
}
