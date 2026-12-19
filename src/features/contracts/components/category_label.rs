use dioxus::prelude::*;

use crate::{
    components::icons::{
        CarIcon, CloudIcon, CreditcardIcon, EnergyIcon, HouseIcon, QuestionIcon, ShieldIcon,
        WifiIcon,
    },
    features::contracts::models::Category,
};

#[component]
pub(crate) fn CategoryLabel(category: Category) -> Element {
    let icon = match category.id.as_str() {
        "energy" => rsx! { EnergyIcon {} },
        "telecom" => rsx! { WifiIcon {} },
        "insurance" => rsx! { ShieldIcon {} },
        "streaming" => rsx! { CloudIcon {} },
        "housing" => rsx! { HouseIcon {} },
        "mobility" => rsx! { CarIcon {} },
        "finance" => rsx! { CreditcardIcon {} },
        _ => rsx! { QuestionIcon {} },
    };

    rsx! {
        span { class: "CategoryLabel",
            {icon}
            span { "{category.display_name()}" }
        }
    }
}
