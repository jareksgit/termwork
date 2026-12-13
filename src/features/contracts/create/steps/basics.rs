use dioxus::prelude::*;

use crate::{
    components::{Input, Radio},
    domain::categories,
    features::contracts::create::CreateContractDraft,
};

#[component]
pub(crate) fn Basics(mut draft: Signal<CreateContractDraft>) -> Element {
    let selected_category = draft.read().category_id.clone();

    rsx! {
        div { class: "CreateContract__field",
            label { r#for: "new-contract-provider", "Anbieter / Vertrag *" }
            Input {
                id: "new-contract-provider",
                placeholder: "z. B. Vodafone CableMax",
                required: true,
                value: draft.read().provider_name.clone(),
                on_value_change: move |value| draft.write().provider_name = value,
            }
        }
        fieldset { class: "CreateContract__categories",
            legend { "Kategorie *" }
            div {
                id: "new-contract-category",
                class: "CreateContract__categoryOptions",
                for category in categories() {
                    label { key: "{category.id}", class: "CreateContract__category",
                        span {
                            span { aria_hidden: "true", "{category.icon} " }
                            "{category.name}"
                        }
                        Radio {
                            name: "category",
                            value: "{category.id}",
                            checked: selected_category == category.id,
                            required: true,
                            on_value_change: move |value| draft.write().category_id = value,
                        }
                    }
                }
            }
        }
    }
}
