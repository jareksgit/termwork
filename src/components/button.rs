use dioxus::prelude::*;

use crate::app::Route;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ButtonVariant {
    Primary,
    Soft,
    DangerText,
    Icon,
    Floating,
    Filter,
    Option,
    Disclosure,
    Toast,
}

impl ButtonVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Primary => "Button Button--primary",
            Self::Soft => "Button Button--soft",
            Self::DangerText => "Button Button--danger-text",
            Self::Icon => "Button Button--icon",
            Self::Floating => "Button Button--floating",
            Self::Filter => "Button Button--filter",
            Self::Option => "Button Button--option",
            Self::Disclosure => "Button Button--disclosure",
            Self::Toast => "Button Button--toast",
        }
    }
}

#[component]
pub(crate) fn Button(
    variant: ButtonVariant,
    #[props(default)] submit: bool,
    #[props(into)] form: Option<String>,
    #[props(into)] aria_label: Option<String>,
    aria_pressed: Option<bool>,
    aria_expanded: Option<bool>,
    onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    rsx! {
        button {
            class: variant.class(),
            r#type: if submit { "submit" } else { "button" },
            form,
            aria_label,
            aria_pressed: aria_pressed.map(|pressed| pressed.to_string()),
            aria_expanded: aria_expanded.map(|expanded| expanded.to_string()),
            onclick: move |event| {
                if let Some(handler) = onclick {
                    handler.call(event);
                }
            },
            {children}
        }
    }
}

#[component]
pub(crate) fn ButtonLink(
    to: Route,
    variant: ButtonVariant,
    #[props(into)] aria_label: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        Link { to, class: variant.class(), aria_label, {children} }
    }
}
