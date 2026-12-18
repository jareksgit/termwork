use super::models::{
    category_for, Basics, BillingCycle, BillingSchedule, BillingSchedules, Contract, ContractModel,
    Details, Document, DocumentType, DurationUnit, ReminderChannel, ReminderRule, ReminderRules,
    Status, TermDeadlines, TermDuration,
};

pub fn seed_contracts() -> Vec<Contract> {
    vec![
        sample_contract(
            "c-vodafone",
            "Vodafone Internet",
            "telecom",
            4499,
            BillingCycle::Monthly,
            "2025-12-01",
            12,
            30,
            DurationUnit::Days,
            "VF-99482104",
            "KD-100284",
            "https://vodafone.example/kuendigung",
        ),
        sample_contract(
            "c-vattenfall",
            "Vattenfall Natur12 Strom",
            "energy",
            8900,
            BillingCycle::Monthly,
            "2026-03-01",
            12,
            1,
            DurationUnit::Months,
            "EL-7741290",
            "KD-200731",
            "kuendigung@vattenfall.example",
        ),
        sample_contract(
            "c-huk24",
            "HUK24 Kfz-Versicherung",
            "mobility",
            58800,
            BillingCycle::Yearly,
            "2026-12-01",
            12,
            1,
            DurationUnit::Months,
            "KFZ-8820194",
            "KD-300462",
            "https://huk24.example/kuendigung",
        ),
        sample_contract(
            "c-allianz",
            "Allianz Privathaftpflicht",
            "insurance",
            890,
            BillingCycle::Monthly,
            "2026-04-01",
            12,
            3,
            DurationUnit::Months,
            "ALZ-3391042",
            "KD-400915",
            "kuendigung@allianz.example",
        ),
        sample_contract(
            "c-spotify",
            "Spotify Duo",
            "streaming",
            1699,
            BillingCycle::Monthly,
            "2025-03-14",
            1,
            0,
            DurationUnit::Days,
            "SP-884120",
            "KD-500618",
            "https://spotify.example/kuendigung",
        ),
        sample_contract(
            "c-fitx",
            "FITX Fitnessstudio",
            "housing",
            2900,
            BillingCycle::Monthly,
            "2026-06-01",
            12,
            1,
            DurationUnit::Months,
            "FX-229104",
            "KD-600357",
            "kuendigung@fitx.example",
        ),
    ]
}

fn sample_contract(
    id: &str,
    provider: &str,
    category_id: &str,
    amount_cents: u64,
    billing_cycle: BillingCycle,
    valid_from: &str,
    minimum_term_months: u16,
    notice_period_value: u16,
    notice_period_unit: DurationUnit,
    contract_number: &str,
    customer_number: &str,
    cancellation_contact: &str,
) -> Contract {
    let contract_id = id.to_string();
    Contract {
        id: contract_id.clone(),
        basics: Basics {
            provider_name: provider.to_string(),
            category: category_for(category_id).expect("Seed contract category exists"),
            status: Status::Active,
        },
        term_deadlines: TermDeadlines {
            start_date: Some(valid_from.to_string()),
            end_date: None,
            model: ContractModel::Recurring,
            first_term: Some(TermDuration::new(minimum_term_months, DurationUnit::Months)),
            renewal: Some(if id == "c-spotify" {
                TermDuration::new(1, DurationUnit::Months)
            } else {
                TermDuration::new(1, DurationUnit::Years)
            }),
            notice: Some(TermDuration::new(notice_period_value, notice_period_unit)),
            term_start_date: None,
            manual_deadline: None,
        },
        billing_schedules: BillingSchedules {
            billing_schedules: vec![BillingSchedule {
                id: format!("{id}-billing-1"),
                contract_id: contract_id.clone(),
                amount_cents,
                currency: "EUR".to_string(),
                billing_cycle,
                valid_from: Some(valid_from.to_string()),
                change_reason: None,
                next_billing_date: None,
                payment_method: None,
            }],
        },
        details: Details {
            contract_number: Some(contract_number.to_string()),
            customer_number: Some(customer_number.to_string()),
            cancellation_url_or_email: Some(cancellation_contact.to_string()),
            notes: None,
            documents: vec![Document {
                id: format!("{id}-document-1"),
                contract_id: contract_id.clone(),
                title: "Vertragsunterlagen".to_string(),
                doc_type: match category_id {
                    "energy" => DocumentType::Invoice,
                    "insurance" => DocumentType::CancellationConfirmation,
                    "housing" => DocumentType::Other,
                    _ => DocumentType::Contract,
                },
                file_path_or_key: "documents/contract.pdf".to_string(),
                mime_type: "application/pdf".to_string(),
                uploaded_at: valid_from.to_string(),
            }],
        },
        reminder_rules: ReminderRules {
            uses_defaults: false,
            reminder_rules: if id == "c-spotify" {
                vec![reminder(&contract_id, 3, ReminderChannel::InApp)]
            } else {
                vec![
                    reminder(&contract_id, 30, ReminderChannel::InApp),
                    reminder(&contract_id, 14, ReminderChannel::Email),
                    reminder(&contract_id, 3, ReminderChannel::Ics),
                ]
            },
        },
    }
}

fn reminder(
    contract_id: &str,
    days_before_deadline: u16,
    channel: ReminderChannel,
) -> ReminderRule {
    ReminderRule {
        id: format!("{contract_id}-reminder-{days_before_deadline}"),
        contract_id: contract_id.to_string(),
        days_before_deadline,
        scheduled_date: None,
        channel,
        is_enabled: true,
        last_triggered_at: None,
    }
}
