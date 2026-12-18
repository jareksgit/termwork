use dioxus::prelude::*;
use dioxus_i18n::t;
use serde::{Deserialize, Serialize};

use crate::{
    app::AppContext,
    components::{
        icons::{CopyCheckIcon, CopyIcon},
        Button, ButtonIcon, ButtonVariant, Divider, Select, SelectOption, Textarea,
    },
    features::contracts::{
        edit::{ContractDraft, ContractFormId, ContractStep},
        models::{Details, Document, DocumentType},
    },
};

use super::{new_ids, optional_text, ContractSectionHeading, DetailRow, FormField};

const DOCUMENT_TYPES: [(DocumentType, &str); 4] = [
    (DocumentType::Contract, "contract"),
    (DocumentType::Invoice, "invoice"),
    (
        DocumentType::CancellationConfirmation,
        "cancellation_confirmation",
    ),
    (DocumentType::Other, "other"),
];

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub(in crate::features::contracts) struct DetailsDraft {
    contract_number: String,
    customer_number: String,
    cancellation_url_or_email: String,
    notes: String,
    documents: Vec<Document>,
}

impl From<&Details> for DetailsDraft {
    fn from(details: &Details) -> Self {
        Self {
            contract_number: details.contract_number.clone().unwrap_or_default(),
            customer_number: details.customer_number.clone().unwrap_or_default(),
            cancellation_url_or_email: details
                .cancellation_url_or_email
                .clone()
                .unwrap_or_default(),
            notes: details.notes.clone().unwrap_or_default(),
            documents: details.documents.clone(),
        }
    }
}

impl DetailsDraft {
    pub(in crate::features::contracts) fn build(&self, id: &str) -> Result<Details, &'static str> {
        let mut ids = new_ids(
            id,
            "document",
            self.documents.iter().map(|document| document.id.as_str()),
        );
        let mut documents = self.documents.clone();
        for document in &mut documents {
            document.title = optional_text(&document.title).ok_or("validation-document-title")?;
            document.file_path_or_key =
                optional_text(&document.file_path_or_key).ok_or("validation-document-path")?;
            if document.id.is_empty() {
                document.id = ids.next().expect("Document ID available");
                document.contract_id = id.to_string();
            }
        }
        Ok(Details {
            contract_number: optional_text(&self.contract_number),
            customer_number: optional_text(&self.customer_number),
            cancellation_url_or_email: optional_text(&self.cancellation_url_or_email),
            notes: (!self.notes.trim().is_empty()).then(|| self.notes.clone()),
            documents,
        })
    }
}

#[component]
pub(in crate::features::contracts) fn SectionDetails(
    details: Details,
    contract_id: String,
) -> Element {
    let date_format = use_context::<AppContext>().date_format();
    rsx! {
        section { class: "ContractSection",
            ContractSectionHeading { step: ContractStep::Details, contract_id }
            dl { class: "ContractSection__facts",
                CopyDetailRow { label: t!("contract-number"), value: details.contract_number }
                CopyDetailRow { label: t!("customer-number"), value: details.customer_number }
                CopyDetailRow { label: t!("cancellation-contact"), value: details.cancellation_url_or_email }
            }
            h3 { {t!("notes")} }
            p { class: "ContractSection__notes", {details.notes.clone().unwrap_or_else(|| t!("notes-empty"))} }
            h3 { {t!("documents")} }
            if details.documents.is_empty() {
                p { {t!("documents-empty")} }
            } else {
                ul { class: "ContractSection__list",
                    for document in details.documents {
                        li { key: "{document.id}",
                            strong { "{document.title}" }
                            p { "{document.doc_type.label()} · {document.file_path_or_key}" }
                            if !document.mime_type.is_empty() {
                                p { "{document.mime_type}" }
                            }
                            if !document.uploaded_at.is_empty() {
                                p { {t!("uploaded-date", date: date_format.format_date(&document.uploaded_at))} }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn CopyDetailRow(
    #[props(into)] label: String,
    #[props(!optional)] value: Option<String>,
) -> Element {
    let mut result = use_signal(|| None::<bool>);
    let Some(value) = value.filter(|value| !value.is_empty()) else {
        return rsx! { DetailRow { label, value: None } };
    };

    rsx! {
        div { class: "DetailRow CopyDetailRow",
            dt { "{label}" }
            dd { class: "CopyDetailRow__value",
                span { "{value}" }
                Button {
                    variant: ButtonVariant::Icon,
                    aria_label: t!("copy-label", label: label.as_str()),
                    onclick: move |_| {
                        let copy = document::eval("await navigator.clipboard.writeText(await dioxus.recv()); return null;");
                        let sent = copy.send(&value).is_ok();
                        spawn(async move {
                            result.set(Some(sent && copy.join::<()>().await.is_ok()));
                        });
                    },
                    if result() == Some(true) {
                        CopyCheckIcon {}
                    } else {
                        CopyIcon {}
                    }
                }
                span { class: "CopyDetailRow__status", role: "status",
                    match result() {
                        Some(true) => t!("copied"),
                        Some(false) => t!("copy-failed"),
                        None => String::new(),
                    }
                }
            }
        }
    }
}

#[component]
pub(in crate::features::contracts) fn FormDetails(mut draft: Signal<ContractDraft>) -> Element {
    let form_id = use_context::<ContractFormId>();
    let notes_id = form_id.field("notes");
    let details = &draft.read().details;

    rsx! {
        FormField {
            id: "number", label: t!("contract-number"),
            value: details.contract_number.clone(),
            on_change: move |value| draft.write().details.contract_number = value,
        }
        FormField {
            id: "customer", label: t!("customer-number"),
            value: details.customer_number.clone(),
            on_change: move |value| draft.write().details.customer_number = value,
        }
        FormField {
            id: "contact", label: t!("cancellation-link"),
            value: details.cancellation_url_or_email.clone(),
            on_change: move |value| draft.write().details.cancellation_url_or_email = value,
        }
        div { class: "CreateContract__field",
            label { r#for: "{notes_id}", {t!("notes")} }
            Textarea {
                id: "{notes_id}",
                rows: "4",
                value: details.notes.clone(),
                on_value_change: move |value| draft.write().details.notes = value,
            }
        }
        for (index, document) in details.documents.iter().enumerate() {
            Divider {}
            {
                let type_id = form_id.field(&format!("document-{index}-type"));
                let doc_type = DOCUMENT_TYPES.iter().find(|(doc_type, _)| *doc_type == document.doc_type).unwrap().1;

                rsx! {
                    fieldset { class: "ContractForm__group",
                        legend { {t!("document-index", index: index + 1)} }
                        FormField {
                            id: format!("document-{index}-title"), label: t!("title"),
                            value: document.title.clone(),
                            on_change: move |value| draft.write().details.documents[index].title = value,
                        }
                        div { class: "CreateContract__field",
                            label { r#for: "{type_id}", {t!("document-type")} }
                            Select {
                                id: "{type_id}",
                                value: doc_type,
                                options: DOCUMENT_TYPES.map(|(kind, value)| SelectOption::new(value, kind.label())).to_vec(),
                                on_value_change: move |value| {
                                    if let Some((kind, _)) = DOCUMENT_TYPES.into_iter().find(|(_, option)| *option == value) {
                                        draft.write().details.documents[index].doc_type = kind;
                                    }
                                },
                            }
                        }
                        FormField {
                            id: format!("document-{index}-path"), label: t!("document-path"),
                            value: document.file_path_or_key.clone(),
                            on_change: move |value| draft.write().details.documents[index].file_path_or_key = value,
                        }
                        FormField {
                            id: format!("document-{index}-mime"), label: t!("mime-type"),
                            value: document.mime_type.clone(),
                            on_change: move |value| draft.write().details.documents[index].mime_type = value,
                        }
                        FormField {
                            id: format!("document-{index}-uploaded-at"), label: t!("uploaded-at"),
                            value: document.uploaded_at.clone(),
                            on_change: move |value| draft.write().details.documents[index].uploaded_at = value,
                        }
                        Button {
                            variant: ButtonVariant::IconText(ButtonIcon::Trash),
                            onclick: move |_| { draft.write().details.documents.remove(index); },
                            {t!("document-remove")}
                        }
                    }
                }
            }
        }
        Divider {}
        Button {
            variant: ButtonVariant::IconText(ButtonIcon::Plus),
            onclick: move |_| draft.write().details.documents.push(Document {
                id: String::new(),
                contract_id: String::new(),
                title: String::new(),
                doc_type: DocumentType::Contract,
                file_path_or_key: String::new(),
                mime_type: String::new(),
                uploaded_at: String::new(),
            }),
            {t!("document-add")}
        }
    }
}
