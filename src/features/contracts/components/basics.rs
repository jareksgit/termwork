use dioxus::prelude::*;
use dioxus_i18n::t;
use serde::{Deserialize, Serialize};

use crate::{
    components::{Badge, BadgeVariant, Input, SegmentControl, SegmentOption},
    features::contracts::{
        edit::{ContractDraft, ContractFormId, ContractStep},
        models::{categories, Basics, Category, Status},
    },
};

use super::{optional_text, ContractSectionHeading, DetailRow};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(in crate::features::contracts) struct BasicsDraft {
    provider_name: String,
    category: Option<Category>,
    status: Status,
}

impl Default for BasicsDraft {
    fn default() -> Self {
        Self {
            provider_name: String::new(),
            category: None,
            status: Status::Active,
        }
    }
}

impl From<&Basics> for BasicsDraft {
    fn from(basics: &Basics) -> Self {
        Self {
            provider_name: basics.provider_name.clone(),
            category: Some(basics.category.clone()),
            status: basics.status,
        }
    }
}

impl BasicsDraft {
    pub(in crate::features::contracts) fn status(&self) -> Status {
        self.status
    }

    pub(in crate::features::contracts) fn build(&self) -> Result<Basics, &'static str> {
        Ok(Basics {
            provider_name: optional_text(&self.provider_name).ok_or("validation-provider")?,
            category: self.category.clone().ok_or("validation-category")?,
            status: self.status,
        })
    }
}

pub(in crate::features::contracts) fn status_badge_variant(status: Status) -> BadgeVariant {
    match status {
        Status::Pending => BadgeVariant::Warning,
        Status::Active => BadgeVariant::Success,
        Status::Cancelled | Status::Ended => BadgeVariant::Neutral,
    }
}

#[component]
pub(in crate::features::contracts) fn SectionBasics(
    basics: Basics,
    contract_id: String,
) -> Element {
    rsx! {
        section { class: "ContractSection",
            ContractSectionHeading { step: ContractStep::Basics, contract_id }
            dl { class: "ContractSection__facts",
                DetailRow {
                    label: t!("provider"),
                    value: Some(basics.provider_name),
                }
                DetailRow {
                    label: t!("category"),
                    value: Some(format!("{} {}", basics.category.icon, basics.category.display_name())),
                }
                div { class: "DetailRow",
                    dt { {t!("status")} }
                    dd {
                        Badge {
                            variant: status_badge_variant(basics.status),
                            label: basics.status.label(),
                            icon: "●",
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub(in crate::features::contracts) fn FormBasics(mut draft: Signal<ContractDraft>) -> Element {
    let form_id = use_context::<ContractFormId>();
    let provider_id = form_id.field("provider");
    let category_id = form_id.field("category");
    let status_id = form_id.field("status");
    let basics = &draft.read().basics;
    let selected_id = basics
        .category
        .as_ref()
        .map(|category| category.id.as_str());
    let mut options = categories();
    if let Some(selected) = &basics.category {
        if let Some(option) = options
            .iter_mut()
            .find(|category| category.id == selected.id)
        {
            *option = selected.clone();
        } else {
            options.push(selected.clone());
        }
    }

    rsx! {
        div { class: "CreateContract__field",
            label { r#for: "{provider_id}", {t!("provider-required")} }
            Input {
                id: "{provider_id}",
                placeholder: t!("provider-placeholder"),
                required: true,
                value: basics.provider_name.clone(),
                on_value_change: move |value| draft.write().basics.provider_name = value,
            }
        }
        SegmentControl {
            id: category_id,
            label: t!("category-required"),
            value: selected_id.unwrap_or_default(),
            required: true,
            options: options.iter().map(|category| SegmentOption {
                value: category.id.clone(),
                label: rsx! {
                    span { aria_hidden: "true", "{category.icon} " }
                    "{category.display_name()}"
                },
            }).collect(),
            on_value_change: move |value: String| {
                if let Some(category) = options.iter().find(|category| category.id == value) {
                    draft.write().basics.category = Some(category.clone());
                }
            },
        }
        SegmentControl {
            id: status_id,
            label: t!("status"),
            value: basics.status.value(),
            options: Status::ALL.into_iter().map(|status| SegmentOption {
                value: status.value().to_string(),
                label: rsx! {
                    Badge { variant: status_badge_variant(status), label: status.label(), icon: "●" }
                },
            }).collect(),
            on_value_change: move |value: String| {
                if let Some(status) = Status::from_value(&value) {
                    draft.write().basics.status = status;
                }
            },
        }
    }
}
