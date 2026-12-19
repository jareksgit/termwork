use chrono::{Datelike, NaiveDate};
use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::AppContext,
    components::{
        Button, ButtonIcon, ButtonVariant, InputField, InputLayout, MultiInput, Notification,
        Select, SelectOption, icons::{CloseIcon, PlusIcon},
    },
    features::contracts::{
        edit::{ContractDraft, ContractFormId},
        models::{ContractModel, DurationUnit, Status, TermDeadlines},
        store::ContractStore,
    },
};

use super::{
    super::{FormCardAction, FormField, FormRow},
    draft::{DurationDraft, NoticeMode},
    highlight::TermHighlight,
};

#[component]
pub(in crate::features::contracts) fn FormTermDeadlines(
    mut draft: Signal<ContractDraft>,
    heading: Option<Element>,
) -> Element {
    let form_id = use_context::<ContractFormId>();
    let today = use_context::<ContractStore>().today();
    let model_id = form_id.field("contract-model");
    let notice_id = form_id.field("notice-mode");
    let data = draft.read();
    let terms = &data.term_deadlines;
    let status = data.basics.status();
    let show_end =
        terms.model == ContractModel::Fixed || matches!(status, Status::Cancelled | Status::Ended);
    let built = if form_id == ContractFormId::Edit {
        terms.build(today).ok()
    } else {
        None
    };
    let notice_value = match terms.notice_mode {
        NoticeMode::UntilEnd => "until-end",
        NoticeMode::Period => "period",
        NoticeMode::Unknown => "unknown",
    };
    let until_end_label = if terms.model.is_recurring() {
        t!("until-renewal")
    } else {
        t!("no-extra-notice")
    };
    let end_help = if terms.model == ContractModel::Fixed {
        t!("fixed-end-help")
    } else {
        t!("confirmed-end-help")
    };
    let manual_help = if terms.model.is_recurring() {
        t!("manual-recurring-help")
    } else {
        t!("manual-deadline-help")
    };
    let advanced = !terms.term_start_date.is_empty()
        || !terms.manual_deadline.is_empty()
        || (!show_end && !terms.end_date.is_empty());
    let mut advanced_open = use_signal(move || advanced);

    rsx! {
        div { class: "CreateContract__card",
        {heading}
        FormField {
            id: "start-date", label: t!("contract-start"), input_type: "date",
            layout: InputLayout::Inline,
            help: t!("contract-start-help"),
            value: terms.start_date.clone(),
            on_change: move |value| draft.write().term_deadlines.start_date = value,
        }
        FormRow { InputField {
            id: model_id.clone(),
            label: t!("contract-model-prompt"),
            layout: InputLayout::Inline,
            help: rsx! { p { class: "ContractForm__help", "{terms.model.explanation()}" } },
            Select {
                id: "{model_id}",
                value: terms.model.value(),
                options: ContractModel::ALL.map(|model| SelectOption::new(model.value(), model.label())).to_vec(),
                on_value_change: move |value| {
                    if let Some(model) = ContractModel::ALL.into_iter().find(|model| model.value() == value) {
                        draft.write().term_deadlines.select_model(model, status);
                    }
                },
            }
        } }
        if terms.model.has_first_term() {
            DurationField {
                id: "first-term", label: t!("first-term"), duration: terms.first_term.clone(),
                term_units: true,
                on_change: move |value| draft.write().term_deadlines.first_term = value,
            }
            if terms.model == ContractModel::OpenEnded {
                p { class: "ContractForm__help ContractForm__help--attached", {t!("minimum-term-help")} }
            }
            if terms.model.is_recurring() {
                DurationField {
                    id: "renewal", label: t!("renewal"), duration: terms.renewal_draft(),
                    term_units: true,
                    on_change: move |value| {
                        let mut data = draft.write();
                        data.term_deadlines.model = ContractModel::Recurring;
                        data.term_deadlines.renewal = value;
                    },
                }
            }
            FormRow { InputField {
                id: notice_id.clone(),
                label: t!("notice-period"),
                layout: InputLayout::Inline,
                help: (terms.notice_mode == NoticeMode::UntilEnd && terms.model.is_recurring()).then(|| rsx! {
                    p { class: "ContractForm__help", {t!("until-renewal-help")} }
                }),
                Select {
                    id: "{notice_id}",
                    value: notice_value,
                    options: vec![
                        SelectOption::new("until-end", until_end_label),
                        SelectOption::new("period", t!("with-notice")),
                        SelectOption::new("unknown", t!("not-yet-known")),
                    ],
                    on_value_change: move |value: String| {
                        draft.write().term_deadlines.notice_mode = match value.as_str() {
                            "until-end" => NoticeMode::UntilEnd,
                            "period" => NoticeMode::Period,
                            _ => NoticeMode::Unknown,
                        };
                    },
                }
            } }
            if terms.notice_mode == NoticeMode::Period {
                DurationField {
                    id: "notice-period", label: t!("notice-duration"), duration: terms.notice.clone(),
                    term_units: false,
                    on_change: move |value| draft.write().term_deadlines.notice = value,
                }
            }
        }
        if show_end {
            FormField {
                id: "end-date", label: t!("contract-end"), input_type: "date",
                layout: InputLayout::Inline,
                help: end_help,
                value: terms.end_date.clone(),
                on_change: move |value| draft.write().term_deadlines.end_date = value,
            }
        }
        if let Some(terms) = built.as_ref() {
            TermPreview { terms: terms.clone(), today, status }
        }
        if form_id == ContractFormId::New {
            FormCardAction {
                label: t!("advanced-settings"),
                icon: rsx! {
                    if advanced_open() { CloseIcon {} } else { PlusIcon {} }
                },
                danger: advanced_open(),
                aria_expanded: advanced_open(),
                onclick: move |_| advanced_open.set(!advanced_open()),
            }
            if advanced_open() {
                FormField {
                    id: "rule-start-date", label: t!("alternate-term-start"), input_type: "date",
                    layout: InputLayout::Inline,
                    help: t!("alternate-start-help"),
                    value: terms.term_start_date.clone(),
                    on_change: move |value| draft.write().term_deadlines.term_start_date = value,
                }
                FormField {
                    id: "cancellation-deadline", label: t!("manual-deadline"), input_type: "date",
                    layout: InputLayout::Inline,
                    help: manual_help.clone(),
                    value: terms.manual_deadline.clone(),
                    on_change: move |value| draft.write().term_deadlines.manual_deadline = value,
                }
                if !show_end {
                    FormField {
                        id: "end-date", label: t!("confirmed-end"), input_type: "date",
                        layout: InputLayout::Inline,
                        help: t!("manual-end-help"),
                        value: terms.end_date.clone(),
                        on_change: move |value| draft.write().term_deadlines.end_date = value,
                    }
                }
            }
        }
        }
        if form_id == ContractFormId::Edit {
            Button {
                variant: ButtonVariant::IconText(ButtonIcon::Plus),
                aria_expanded: advanced_open(),
                onclick: move |_| advanced_open.set(!advanced_open()),
                {t!("advanced-settings")}
            }
            if advanced_open() {
                div { class: "CreateContract__card",
                    FormField {
                        id: "rule-start-date", label: t!("alternate-term-start"), input_type: "date",
                        layout: InputLayout::Inline,
                        help: t!("alternate-start-help"),
                        value: terms.term_start_date.clone(),
                        on_change: move |value| draft.write().term_deadlines.term_start_date = value,
                    }
                    FormField {
                        id: "cancellation-deadline", label: t!("manual-deadline"), input_type: "date",
                        layout: InputLayout::Inline,
                        help: manual_help,
                        value: terms.manual_deadline.clone(),
                        on_change: move |value| draft.write().term_deadlines.manual_deadline = value,
                    }
                    if !show_end {
                        FormField {
                            id: "end-date", label: t!("confirmed-end"), input_type: "date",
                            layout: InputLayout::Inline,
                            help: t!("manual-end-help"),
                            value: terms.end_date.clone(),
                            on_change: move |value| draft.write().term_deadlines.end_date = value,
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DurationField(
    id: &'static str,
    #[props(into)] label: String,
    duration: DurationDraft,
    term_units: bool,
    on_change: EventHandler<DurationDraft>,
) -> Element {
    let form_id = use_context::<ContractFormId>();
    let units: &[DurationUnit] = if term_units {
        &DurationUnit::TERM_UNITS
    } else {
        &DurationUnit::ALL
    };
    let value = duration.value.clone();
    let unit = duration.unit;
    rsx! {
        FormRow { MultiInput {
            id: form_id.field(id),
            unit_id: form_id.field(&format!("{id}-unit")),
            label,
            layout: InputLayout::Inline,
            unit_label: t!("time-unit"),
            inputmode: "numeric",
            value: duration.value,
            unit: unit.value(),
            unit_options: units.iter().map(|unit| SelectOption::new(unit.value(), unit.label())).collect(),
            on_value_change: move |value| on_change.call(DurationDraft { value, unit }),
            on_unit_change: move |selected: String| {
                if let Some(unit) = units.iter().copied().find(|unit| unit.value() == selected) {
                    on_change.call(DurationDraft { value: value.clone(), unit });
                }
            },
        } }
    }
}

#[component]
fn TermPreview(terms: TermDeadlines, today: NaiveDate, status: Status) -> Element {
    let date_format = use_context::<AppContext>().date_format();
    let dates = terms.calculate(today, status);
    let active = matches!(status, Status::Active | Status::Pending);
    let summary = if terms.end_date.is_some() || !active {
        String::new()
    } else if terms.model.is_recurring() {
        match (terms.first_term, terms.renewal_interval(), terms.notice) {
            (Some(first), Some(renewal), Some(notice)) => {
                let mut summary = if renewal.months() == Some(1) && first.months() == Some(1) {
                    match terms.anchor() {
                        Some(anchor) if anchor.day() <= 28 => {
                            t!("subscription-month-day", day: anchor.day())
                        }
                        Some(anchor) => t!("subscription-month-last", day: anchor.day()),
                        None => t!("subscription-auto"),
                    }
                } else {
                    t!("recurring-summary", first: first.label(), renewal: renewal.label())
                };
                if notice.value == 0 {
                    summary.push(' ');
                    summary.push_str(&t!("renewal-cancel-day-before"));
                } else {
                    summary.push(' ');
                    summary.push_str(&t!("notice-minimum", notice: notice.label()));
                }
                if terms.anchor().is_none() {
                    summary.push(' ');
                    summary.push_str(&t!("add-start-for-dates"));
                }
                summary
            }
            _ => t!("repeat-unknown"),
        }
    } else if terms.model == ContractModel::OpenEnded {
        match (terms.first_term, terms.notice) {
            (Some(first), Some(notice)) if notice.value == 0 => {
                t!("open-ended-first-no-notice", first: first.label())
            }
            (Some(first), Some(notice)) => {
                t!("open-ended-first-notice", first: first.label(), notice: notice.label())
            }
            (None, Some(notice)) if notice.value == 0 => t!("open-ended-no-notice"),
            (None, Some(notice)) => t!("open-ended-notice", notice: notice.label()),
            (_, None) => t!("open-ended-unknown"),
        }
    } else {
        String::new()
    };
    let earliest_end = dates
        .earliest_end
        .filter(|_| dates.manual && terms.model.has_first_term() && terms.end_date.is_none());
    rsx! {
        if active && terms.model == ContractModel::Unknown && dates.deadline.is_none() && dates.final_end.is_none() {
            Notification {
                headline: t!("terms-unknown"),
                description: t!("terms-later"),
            }
        } else {
            if !summary.is_empty() {
                p { class: "ContractForm__help", "{summary}" }
            }
            TermHighlight { terms, dates, status, today }
            if let Some(end) = earliest_end {
                p { class: "ContractForm__help", {t!("earliest-end-date", date: date_format.display_date(end))} }
            }
        }
    }
}
