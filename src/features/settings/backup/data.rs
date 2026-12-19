use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::{
    app::AppContext,
    features::{
        contracts::{models::Contract, store::ContractStore},
        settings::models::{ColorScheme, Currency, DateFormat, Language},
    },
};

const FORMAT: &str = "termwork";
const VERSION: u32 = 1;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum BackupError {
    Invalid,
    Version,
    File,
    Demo,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ImportMode {
    Merge,
    Restore,
}

#[derive(Clone, Serialize, Deserialize)]
struct Settings {
    language: Language,
    currency: Currency,
    date_format: DateFormat,
    color_scheme: ColorScheme,
    reduce_motion: bool,
}

#[derive(Clone, Serialize, Deserialize)]
struct BackupData {
    contracts: Vec<Contract>,
    payment_methods: Vec<String>,
    settings: Settings,
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Backup {
    format: String,
    version: u32,
    exported_at: String,
    data: BackupData,
}

impl Backup {
    pub(super) fn capture(store: ContractStore, app: AppContext) -> Result<Self, BackupError> {
        let (contracts, payment_methods) = store.backup_data().ok_or(BackupError::Demo)?;
        Ok(Self {
            format: FORMAT.to_string(),
            version: VERSION,
            exported_at: chrono::Utc::now().to_rfc3339(),
            data: BackupData {
                contracts,
                payment_methods,
                settings: Settings {
                    language: app.language(),
                    currency: app.currency(),
                    date_format: app.date_format(),
                    color_scheme: app.color_scheme(),
                    reduce_motion: app.reduce_motion(),
                },
            },
        })
    }

    pub(super) fn encode(&self) -> Result<String, BackupError> {
        serde_json::to_string_pretty(self).map_err(|_| BackupError::Invalid)
    }

    pub(super) fn decode(content: &str) -> Result<Self, BackupError> {
        #[derive(Deserialize)]
        struct Header {
            format: String,
            version: u32,
        }

        let content = content.trim_start_matches('\u{feff}');
        let header: Header = serde_json::from_str(content).map_err(|_| BackupError::Invalid)?;
        if header.format != FORMAT {
            return Err(BackupError::Invalid);
        }
        if header.version != VERSION {
            return Err(BackupError::Version);
        }
        let backup: Self = serde_json::from_str(content).map_err(|_| BackupError::Invalid)?;
        let mut ids = HashSet::new();
        for contract in &backup.data.contracts {
            if contract.id.trim().is_empty()
                || contract.basics.provider_name.trim().is_empty()
                || !ids.insert(&contract.id)
            {
                return Err(BackupError::Invalid);
            }
        }
        Ok(backup)
    }

    pub(super) fn contract_count(&self) -> usize {
        self.data.contracts.len()
    }

    pub(super) fn apply(
        self,
        mode: ImportMode,
        store: ContractStore,
        app: AppContext,
    ) -> Result<(), BackupError> {
        let BackupData {
            contracts,
            payment_methods,
            settings,
        } = self.data;
        let (mut current_contracts, mut current_methods) =
            store.backup_data().ok_or(BackupError::Demo)?;
        let (contracts, payment_methods) = match mode {
            ImportMode::Restore => (contracts, payment_methods),
            ImportMode::Merge => {
                merge_contracts(&mut current_contracts, contracts);
                current_methods.extend(payment_methods);
                (current_contracts, current_methods)
            }
        };
        if !store.replace_backup_data(contracts, payment_methods) {
            return Err(BackupError::Demo);
        }
        app.set_currency(settings.currency);
        app.set_date_format(settings.date_format);
        app.set_color_scheme(settings.color_scheme);
        app.set_reduce_motion(settings.reduce_motion);
        app.set_language(settings.language);
        Ok(())
    }
}

fn merge_contracts(current: &mut Vec<Contract>, incoming: Vec<Contract>) {
    for mut contract in incoming {
        let original_id = contract.id.clone();
        let mut collision = 0;
        loop {
            match current.iter().find(|existing| existing.id == contract.id) {
                None => {
                    current.push(contract);
                    break;
                }
                Some(existing) if existing == &contract => break,
                Some(_) => {
                    collision += 1;
                    rekey_contract(&mut contract, format!("{original_id}-import-{collision}"));
                }
            }
        }
    }
}

fn rekey_contract(contract: &mut Contract, id: String) {
    for (index, schedule) in contract
        .billing_schedules
        .billing_schedules
        .iter_mut()
        .enumerate()
    {
        schedule.id = format!("{id}-billing-{}", index + 1);
        schedule.contract_id.clone_from(&id);
    }
    for (index, document) in contract.details.documents.iter_mut().enumerate() {
        document.id = format!("{id}-document-{}", index + 1);
        document.contract_id.clone_from(&id);
    }
    for (index, reminder) in contract
        .reminder_rules
        .reminder_rules
        .iter_mut()
        .enumerate()
    {
        reminder.id = format!("{id}-reminder-{}", index + 1);
        reminder.contract_id.clone_from(&id);
    }
    contract.id = id;
}
