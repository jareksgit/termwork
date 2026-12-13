use dioxus::prelude::*;

use crate::{
    components::{Input, Textarea},
    features::contracts::create::CreateContractDraft,
};

#[component]
pub(crate) fn Other(mut draft: Signal<CreateContractDraft>) -> Element {
    rsx! {
        div { class: "CreateContract__fieldRow",
            div { class: "CreateContract__field",
                label { r#for: "new-contract-number", "Vertragsnummer" }
                Input {
                    id: "new-contract-number",
                    value: draft.read().contract_number.clone(),
                    on_value_change: move |value| draft.write().contract_number = value,
                }
            }
            div { class: "CreateContract__field",
                label { r#for: "new-contract-customer", "Kundennummer" }
                Input {
                    id: "new-contract-customer",
                    value: draft.read().customer_number.clone(),
                    on_value_change: move |value| draft.write().customer_number = value,
                }
            }
        }
        div { class: "CreateContract__field",
            label { r#for: "new-contract-contact", "Link oder E-Mail für Kündigung" }
            Input {
                id: "new-contract-contact",
                value: draft.read().cancellation_contact.clone(),
                on_value_change: move |value| draft.write().cancellation_contact = value,
            }
        }
        div { class: "CreateContract__field",
            label { r#for: "new-contract-notes", "Notizen & Besonderheiten" }
            Textarea {
                id: "new-contract-notes",
                rows: "4",
                value: draft.read().notes.clone(),
                on_value_change: move |value| draft.write().notes = value,
            }
        }
    }
}
