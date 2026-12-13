use dioxus::prelude::*;

use crate::{
    components::{Badge, BadgeVariant},
    domain::{format_date, format_euro, BillingTerm},
};

#[component]
pub(crate) fn TimeLine(mut terms: Vec<BillingTerm>) -> Element {
    let today = use_resource(|| async {
        document::eval(
            r#"
            const now = new Date();
            const month = String(now.getMonth() + 1).padStart(2, "0");
            const day = String(now.getDate()).padStart(2, "0");
            dioxus.send(`${now.getFullYear()}-${month}-${day}`);
            "#,
        )
        .recv::<String>()
        .await
        .ok()
    });
    let day = today();
    let reference_date = day.as_ref().and_then(|date| date.as_deref());
    terms.sort_by(|first, second| first.valid_from.cmp(&second.valid_from));

    rsx! {
        section { class: "TimeLine",
            h2 { "Kosten-Timeline (Preisstufen)" }
            if terms.is_empty() {
                p { "Keine Preisstufen hinterlegt." }
            } else {
                ol { class: "TimeLine__list",
                    for term in terms {
                        {
                            let (class, badge) = match (term.valid_from.as_deref(), reference_date) {
                                (Some(from), Some(date)) if from > date => (
                                    "TimeLine__item TimeLine__item--upcoming",
                                    Some((BadgeVariant::Warning, "Geplant")),
                                ),
                                (Some(_), Some(date)) if term.valid_to.as_deref().is_none_or(|end| end >= date) => (
                                    "TimeLine__item TimeLine__item--current",
                                    Some((BadgeVariant::Success, "Aktuell")),
                                ),
                                _ => ("TimeLine__item", None),
                            };
                            let period = match (term.valid_from.as_deref(), term.valid_to.as_deref()) {
                                (Some(from), Some(to)) => format!("{} – {}", format_date(from), format_date(to)),
                                (Some(from), None) => format!("Ab {} (unbefristet)", format_date(from)),
                                (None, Some(to)) => format!("Bis {}", format_date(to)),
                                (None, None) => "Startdatum offen".to_string(),
                            };
                            rsx! {
                                li { key: "{term.id}", class,
                                    div { class: "TimeLine__price",
                                        strong { "{format_euro(term.amount_cents)} · {term.billing_cycle.label()}" }
                                        if let Some((variant, label)) = badge {
                                            Badge { variant, label }
                                        }
                                    }
                                    p { class: "TimeLine__period", "{period}" }
                                    if let Some(reason) = term.change_reason.as_deref().filter(|reason| !reason.is_empty()) {
                                        p { class: "TimeLine__reason", "{reason}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
