use dioxus::prelude::*;

#[component]
pub(crate) fn CostSummaryCard(
    label: String,
    title_id: Option<&'static str>,
    value: String,
    status: Option<Element>,
    #[props(into)] interval: Option<String>,
    #[props(into)] primary_detail: Option<String>,
    #[props(into)] secondary_detail: Option<String>,
    #[props(default)] active_indicator: bool,
    additional: Option<Element>,
) -> Element {
    rsx! {
        section { class: "CostSummaryCard",
            div { class: "CostSummaryCard__heading",
                if let Some(title_id) = title_id {
                    h1 { id: title_id, class: "CostSummaryCard__label", "{label}" }
                } else {
                    div { class: "CostSummaryCard__label", "{label}" }
                }
                {status}
            }
            div { class: "CostSummaryCard__total",
                span { "{value}" }
                if let Some(interval) = interval {
                    span { class: "CostSummaryCard__interval", "/ {interval}" }
                }
            }
            if let Some(primary_detail) = primary_detail {
                div { class: "CostSummaryCard__footer",
                    if active_indicator {
                        span { class: "CostSummaryCard__indicator", aria_hidden: "true" }
                    }
                    span { "{primary_detail}" }
                    if let Some(detail) = secondary_detail {
                        span { class: "CostSummaryCard__divider", aria_hidden: "true", "·" }
                        span { "{detail}" }
                    }
                }
            }
            if let Some(additional) = additional {
                div { class: "CostSummaryCard__additional", {additional} }
            }
            div { class: "CostSummaryCard__art", aria_hidden: "true", "↗" }
        }
    }
}
