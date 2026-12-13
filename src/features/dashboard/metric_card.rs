use dioxus::prelude::*;

#[component]
pub fn MetricCard(label: String, value: String, note: String, icon: String) -> Element {
    rsx! {
        article { class: "MetricCard",
            div { class: "MetricCard__top",
                span { class: "MetricCard__icon", "{icon}" }
                span { "{label}" }
            }
            strong { class: "MetricCard__value", "{value}" }
            span { class: "MetricCard__note", "{note}" }
        }
    }
}
