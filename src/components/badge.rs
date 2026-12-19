use dioxus::prelude::*;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum BadgeVariant {
    #[default]
    Neutral,
    Success,
    Info,
    Warning,
    Danger,
}

#[component]
pub(crate) fn Badge(
    #[props(default)] variant: BadgeVariant,
    #[props(into)] label: String,
    #[props(into)] icon: Option<String>,
) -> Element {
    let class = match variant {
        BadgeVariant::Neutral => "Badge",
        BadgeVariant::Success => "Badge Badge--success",
        BadgeVariant::Info => "Badge Badge--info",
        BadgeVariant::Warning => "Badge Badge--warning",
        BadgeVariant::Danger => "Badge Badge--danger",
    };

    rsx! {
        span { class,
            if let Some(icon) = icon {
                span { aria_hidden: "true", "{icon}" }
            }
            "{label}"
        }
    }
}
