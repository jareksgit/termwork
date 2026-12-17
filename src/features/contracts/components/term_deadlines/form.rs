use chrono::{Datelike, NaiveDate};
use dioxus::prelude::*;

use crate::{
    components::{
        Button, ButtonIcon, ButtonVariant, Divider, Info, MultiInput, Select, SelectOption,
    },
    domain::{display_date, format_date, ContractModel, DurationUnit, Status, TermDeadlines},
    features::contracts::{
        edit::{ContractDraft, ContractFormId},
        store::ContractStore,
    },
};

use super::{
    super::FormField,
    draft::{DurationDraft, NoticeMode},
};

#[component]
pub(in crate::features::contracts) fn FormTermDeadlines(
    mut draft: Signal<ContractDraft>,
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
    let built = terms.build(today).ok();
    let notice_value = match terms.notice_mode {
        NoticeMode::UntilEnd => "until-end",
        NoticeMode::Period => "period",
        NoticeMode::Unknown => "unknown",
    };
    let until_end_label = if terms.model.is_recurring() {
        "Bis zur nächsten Verlängerung"
    } else {
        "Ohne zusätzliche Frist"
    };
    let end_help = if terms.model == ContractModel::Fixed {
        "An diesem Tag endet dein Vertrag automatisch. Leer lassen, wenn das Datum unbekannt ist."
    } else {
        "Bestätigtes Ende deines Vertrags. Leer lassen, wenn das Datum noch unbekannt ist."
    };
    let manual_help = if terms.model.is_recurring() {
        "Überschreibt die Frist der aktuellen Laufzeit. Danach gelten wieder deine Vertragsbedingungen."
    } else {
        "Trage einen konkreten Kündigungstermin ein, wenn du ihn vom Anbieter kennst."
    };
    let advanced = !terms.term_start_date.is_empty()
        || !terms.manual_deadline.is_empty()
        || (!show_end && !terms.end_date.is_empty());
    let mut advanced_open = use_signal(move || advanced);

    rsx! {
        FormField {
            id: "start-date", label: "Vertragsbeginn", input_type: "date",
            help: "Seit wann läuft dein Vertrag?",
            value: terms.start_date.clone(),
            on_change: move |value| draft.write().term_deadlines.start_date = value,
        }
        div { class: "CreateContract__field",
            label { r#for: "{model_id}", "Wie läuft dein Vertrag weiter?" }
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
            p { class: "ContractForm__help", "{terms.model.explanation()}" }
        }
        if terms.model.has_first_term() {
            DurationField {
                id: "first-term", label: "Erste Laufzeit", duration: terms.first_term.clone(),
                term_units: true,
                on_change: move |value| draft.write().term_deadlines.first_term = value,
            }
            if terms.model == ContractModel::OpenEnded {
                p { class: "ContractForm__help ContractForm__help--attached", "Leer lassen, wenn dein Vertrag keine Mindestlaufzeit hat." }
            }
            if terms.model.is_recurring() {
                DurationField {
                    id: "renewal", label: "Verlängerung", duration: terms.renewal_draft(),
                    term_units: true,
                    on_change: move |value| {
                        let mut data = draft.write();
                        data.term_deadlines.model = ContractModel::Recurring;
                        data.term_deadlines.renewal = value;
                    },
                }
            }
            div { class: "CreateContract__field",
                label { r#for: "{notice_id}", "Kündigungsfrist" }
                Select {
                    id: "{notice_id}",
                    value: notice_value,
                    options: vec![
                        SelectOption::new("until-end", until_end_label),
                        SelectOption::new("period", "Mit Kündigungsfrist"),
                        SelectOption::new("unknown", "Noch unbekannt"),
                    ],
                    on_value_change: move |value: String| {
                        draft.write().term_deadlines.notice_mode = match value.as_str() {
                            "until-end" => NoticeMode::UntilEnd,
                            "period" => NoticeMode::Period,
                            _ => NoticeMode::Unknown,
                        };
                    },
                }
                if terms.notice_mode == NoticeMode::UntilEnd && terms.model.is_recurring() {
                    p { class: "ContractForm__help", "Du kannst bis einschließlich zum Tag vor der nächsten Verlängerung kündigen." }
                }
            }
            if terms.notice_mode == NoticeMode::Period {
                DurationField {
                    id: "notice-period", label: "Dauer der Kündigungsfrist", duration: terms.notice.clone(),
                    term_units: false,
                    on_change: move |value| draft.write().term_deadlines.notice = value,
                }
            }
        }
        if show_end {
            FormField {
                id: "end-date", label: "Vertragsende", input_type: "date",
                help: end_help,
                value: terms.end_date.clone(),
                on_change: move |value| draft.write().term_deadlines.end_date = value,
            }
        }
        if let Some(terms) = built.as_ref() {
            TermPreview { terms: terms.clone(), today, status }
        }
        Divider {}
        Button {
            variant: ButtonVariant::IconText(ButtonIcon::Plus),
            aria_expanded: advanced_open(),
            onclick: move |_| advanced_open.set(!advanced_open()),
            "Weitere Einstellungen"
        }
        if advanced_open() {
            div { class: "ContractForm__advancedFields",
                FormField {
                    id: "rule-start-date", label: "Abweichender Laufzeitbeginn", input_type: "date",
                    help: "Nur ausfüllen, wenn die Laufzeit an einem anderen Datum beginnt als der Vertrag.",
                    value: terms.term_start_date.clone(),
                    on_change: move |value| draft.write().term_deadlines.term_start_date = value,
                }
                FormField {
                    id: "cancellation-deadline", label: "Einmalig abweichender Kündigungstermin", input_type: "date",
                    help: manual_help,
                    value: terms.manual_deadline.clone(),
                    on_change: move |value| draft.write().term_deadlines.manual_deadline = value,
                }
                if !show_end {
                    FormField {
                        id: "end-date", label: "Bestätigtes Vertragsende", input_type: "date",
                        help: "Leer lassen, solange dein Vertrag weiterläuft. Trage hier ein bereits vereinbartes endgültiges Ende ein.",
                        value: terms.end_date.clone(),
                        on_change: move |value| draft.write().term_deadlines.end_date = value,
                    }
                }
            }
        }
    }
}

#[component]
fn DurationField(
    id: &'static str,
    label: &'static str,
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
        MultiInput {
            id: form_id.field(id),
            unit_id: form_id.field(&format!("{id}-unit")),
            label,
            unit_label: "Zeiteinheit",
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
        }
    }
}

#[component]
fn TermPreview(terms: TermDeadlines, today: NaiveDate, status: Status) -> Element {
    let dates = terms.calculate(today, status);
    let summary = if let Some(end) = terms.end_date.as_deref() {
        format!("Dein Vertrag endet am {}.", format_date(end))
    } else if terms.model == ContractModel::Fixed {
        "Dein Vertrag endet automatisch. Ergänze das Datum, sobald du es kennst.".to_string()
    } else if terms.model.is_recurring() {
        match (terms.first_term, terms.renewal_interval(), terms.notice) {
            (Some(first), Some(renewal), Some(notice)) => {
                let mut summary = if renewal.months() == Some(1) && first.months() == Some(1) {
                    match terms.anchor() {
                        Some(anchor) if anchor.day() <= 28 => format!("Dein Abo verlängert sich jeden Monat am {}.", anchor.day()),
                        Some(anchor) => format!("Dein Abo verlängert sich jeden Monat am {}. oder am letzten Tag kürzerer Monate.", anchor.day()),
                        None => "Dein Abo verlängert sich jeden Monat automatisch.".to_string(),
                    }
                } else {
                    format!("Dein Vertrag läuft zunächst {} und verlängert sich anschließend jeweils um {}.", first.label(), renewal.label())
                };
                if notice.value == 0 {
                    summary.push_str(" Du kannst bis zum Vortag der Verlängerung kündigen.");
                } else {
                    summary.push_str(&format!(" Du musst mindestens {} vor Ablauf der jeweiligen Laufzeit kündigen.", notice.label()));
                }
                if terms.anchor().is_none() { summary.push_str(" Ergänze den Vertragsbeginn für konkrete Termine."); }
                summary
            }
            _ => "Dein Vertrag verlängert sich automatisch. Ergänze die Laufzeiten und die Kündigungsfrist für konkrete Termine.".to_string(),
        }
    } else if terms.model == ContractModel::OpenEnded {
        let first = terms
            .first_term
            .map(|term| {
                format!(
                    "Nach einer ersten Laufzeit von {} kannst du den Vertrag jederzeit",
                    term.label()
                )
            })
            .unwrap_or_else(|| "Du kannst den Vertrag jederzeit".to_string());
        match terms.notice {
            Some(notice) if notice.value == 0 => format!("{first} ohne zusätzliche Frist beenden."),
            Some(notice) => format!("{first} beenden. Die Kündigungsfrist beträgt {}.", notice.label()),
            None => "Dein Vertrag läuft weiter, bis du kündigst. Ergänze die Kündigungsfrist, sobald du sie kennst.".to_string(),
        }
    } else {
        String::new()
    };
    let summary = if status == Status::Cancelled && terms.end_date.is_none() {
        "Dein Vertrag ist gekündigt. Ergänze das bestätigte Vertragsende, sobald du es kennst."
            .to_string()
    } else if status == Status::Ended && terms.end_date.is_none() {
        "Dein Vertrag ist beendet. Du kannst das tatsächliche Vertragsende ergänzen.".to_string()
    } else {
        summary
    };
    let event = dates.upcoming(today);
    let earliest_end = dates
        .earliest_end
        .filter(|_| terms.model.has_first_term() && terms.end_date.is_none());
    rsx! {
        if summary.is_empty() {
            Info {
                headline: "Deine Vertragsbedingungen sind noch unbekannt.",
                description: "Du kannst sie später ergänzen.",
            }
        }
        if !summary.is_empty() || event.is_some() || earliest_end.is_some() {
            div { class: "ContractForm__preview", aria_live: "polite",
                if !summary.is_empty() {
                    p { "{summary}" }
                }
                if let Some(event) = event {
                    div { class: "CreateContract__deadlinePreview",
                        span { "{event.kind.label()}" }
                        strong { "{display_date(event.date)}" }
                    }
                }
                if let Some(end) = earliest_end {
                    div { class: "ContractForm__previewEnd",
                        span { "Frühestes Vertragsende" }
                        strong { "{display_date(end)}" }
                    }
                }
            }
        }
    }
}
