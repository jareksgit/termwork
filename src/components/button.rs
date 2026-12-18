use dioxus::prelude::*;

use crate::app::Route;

use super::icons::{PlusIcon, TrashIcon};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ButtonIcon {
    Plus,
    Trash,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ButtonVariant {
    Primary,
    Soft,
    Danger,
    IconText(ButtonIcon),
    Icon,
    Floating,
    Filter,
    Option,
    Toast,
}

impl ButtonVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Primary => "Button Button--primary",
            Self::Soft => "Button Button--soft",
            Self::Danger => "Button Button--icon-text Button--danger",
            Self::IconText(ButtonIcon::Plus) => "Button Button--icon-text",
            Self::IconText(ButtonIcon::Trash) => {
                "Button Button--icon-text Button--icon-text-danger"
            }
            Self::Icon => "Button Button--icon",
            Self::Floating => "Button Button--floating",
            Self::Filter => "Button Button--filter",
            Self::Option => "Button Button--option",
            Self::Toast => "Button Button--toast",
        }
    }

    fn leading_icon(self) -> Option<Element> {
        match self {
            Self::IconText(ButtonIcon::Plus) => Some(rsx! { PlusIcon {} }),
            Self::Danger | Self::IconText(ButtonIcon::Trash) => Some(rsx! { TrashIcon {} }),
            _ => None,
        }
    }
}

#[component]
pub(crate) fn Button(
    variant: ButtonVariant,
    #[props(default)] submit: bool,
    #[props(default)] disabled: bool,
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
            disabled,
            form,
            aria_label,
            aria_pressed: aria_pressed.map(|pressed| pressed.to_string()),
            aria_expanded: aria_expanded.map(|expanded| expanded.to_string()),
            onclick: move |event| {
                if let Some(handler) = onclick {
                    handler.call(event);
                }
            },
            if let Some(icon) = variant.leading_icon() {
                span { class: "Button__leadingIcon", aria_hidden: "true", {icon} }
            }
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
        Link { to, class: variant.class(), aria_label,
            if let Some(icon) = variant.leading_icon() {
                span { class: "Button__leadingIcon", aria_hidden: "true", {icon} }
            }
            {children}
        }
    }
}
