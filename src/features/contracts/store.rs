use chrono::NaiveDate;
use dioxus::prelude::*;
use dioxus_sdk_storage::{use_storage, LocalStorage, SessionStorage, StorageBacking};

use crate::domain::{today, Contract};

use super::{edit::ContractDraft, mock::seed_contracts};

const CONTRACTS_KEY: &str = "termwork.contracts.v2";
const MOCK_MODE_KEY: &str = "termwork.use-mock-data.v1";
const CONFIRM_DELETE_KEY: &str = "termwork.confirm-delete.v1";
const DRAFT_KEY: &str = "termwork.contract-draft.v2";
const MOCK_DRAFT_KEY: &str = "termwork.mock-contract-draft.v2";

#[derive(Clone, Copy)]
pub(crate) struct ContractStore {
    current_date: Signal<NaiveDate>,
    mock_mode: Signal<bool>,
    confirm_delete: Signal<bool>,
    saved_contracts: Signal<Vec<Contract>>,
    mock_contracts: Signal<Vec<Contract>>,
    saved_draft: Signal<ContractDraft>,
    mock_draft: Signal<ContractDraft>,
}

pub(crate) enum SaveContractError<E> {
    Invalid(E),
    Missing,
}

pub(crate) fn use_contract_store_provider() {
    let mut current_date = use_signal(today);
    use_future(move || async move {
        loop {
            let timer = document::eval(
                "await new Promise(resolve => setTimeout(resolve, 60000)); return null;",
            );
            if timer.join::<()>().await.is_err() {
                break;
            }
            let date = today();
            if *current_date.peek() != date {
                current_date.set(date);
            }
        }
    });
    let mock_mode = use_signal(|| LocalStorage::get(&MOCK_MODE_KEY.to_string()).unwrap_or(false));
    let confirm_delete =
        use_signal(|| LocalStorage::get(&CONFIRM_DELETE_KEY.to_string()).unwrap_or(true));
    let saved_contracts = use_signal(|| {
        if mock_mode() {
            Vec::new()
        } else {
            LocalStorage::get(&CONTRACTS_KEY.to_string()).unwrap_or_default()
        }
    });
    let mock_contracts = use_signal(seed_contracts);
    let saved_draft =
        use_storage::<SessionStorage, _>(DRAFT_KEY.to_string(), ContractDraft::default);
    let mock_draft =
        use_storage::<SessionStorage, _>(MOCK_DRAFT_KEY.to_string(), ContractDraft::default);

    use_context_provider(|| ContractStore {
        current_date,
        mock_mode,
        confirm_delete,
        saved_contracts,
        mock_contracts,
        saved_draft,
        mock_draft,
    });
}

impl ContractStore {
    pub(crate) fn today(self) -> NaiveDate {
        (self.current_date)()
    }

    pub(crate) fn uses_mock_data(self) -> bool {
        (self.mock_mode)()
    }

    pub(crate) fn set_mock_data(mut self, enabled: bool) {
        LocalStorage::set(MOCK_MODE_KEY.to_string(), &enabled);
        if !enabled {
            self.saved_contracts
                .set(LocalStorage::get(&CONTRACTS_KEY.to_string()).unwrap_or_default());
        }
        self.mock_mode.set(enabled);
    }

    pub(crate) fn confirms_deletion(self) -> bool {
        (self.confirm_delete)()
    }

    pub(crate) fn set_confirm_delete(mut self, enabled: bool) {
        LocalStorage::set(CONFIRM_DELETE_KEY.to_string(), &enabled);
        self.confirm_delete.set(enabled);
    }

    pub(crate) fn new_contract_draft(self) -> Signal<ContractDraft> {
        if self.uses_mock_data() {
            self.mock_draft
        } else {
            self.saved_draft
        }
    }

    fn active_contracts(self) -> Signal<Vec<Contract>> {
        if self.uses_mock_data() {
            self.mock_contracts
        } else {
            self.saved_contracts
        }
    }

    pub(crate) fn list(self) -> Vec<Contract> {
        (self.active_contracts())()
    }

    pub(crate) fn find(self, id: &str) -> Option<Contract> {
        self.active_contracts()
            .read()
            .iter()
            .find(|contract| contract.id == id)
            .cloned()
    }

    pub(crate) fn delete(mut self, id: &str) {
        if self.uses_mock_data() {
            self.mock_contracts
                .write()
                .retain(|contract| contract.id != id);
        } else {
            let key = CONTRACTS_KEY.to_string();
            let mut contracts = LocalStorage::get(&key).unwrap_or_else(|| (self.saved_contracts)());
            contracts.retain(|contract| contract.id != id);
            LocalStorage::set(key, &contracts);
            self.saved_contracts.set(contracts);
        }
    }

    pub(crate) fn save<E>(
        mut self,
        id: Option<&str>,
        build: impl FnOnce(String) -> Result<Contract, E>,
    ) -> Result<(), SaveContractError<E>> {
        if self.uses_mock_data() {
            let mut contracts = self.mock_contracts.read().clone();
            save_contract(&mut contracts, id, build)?;
            self.mock_contracts.set(contracts);
        } else {
            let key = CONTRACTS_KEY.to_string();
            let mut contracts = LocalStorage::get(&key).unwrap_or_else(|| (self.saved_contracts)());
            save_contract(&mut contracts, id, build)?;
            LocalStorage::set(key, &contracts);
            self.saved_contracts.set(contracts);
        }
        Ok(())
    }
}

fn save_contract<E>(
    contracts: &mut Vec<Contract>,
    id: Option<&str>,
    build: impl FnOnce(String) -> Result<Contract, E>,
) -> Result<(), SaveContractError<E>> {
    if let Some(id) = id {
        let existing = contracts
            .iter_mut()
            .find(|contract| contract.id == id)
            .ok_or(SaveContractError::Missing)?;
        *existing = build(id.to_string()).map_err(SaveContractError::Invalid)?;
    } else {
        let id = (contracts.len() + 1..)
            .map(|number| format!("contract-{number}"))
            .find(|id| contracts.iter().all(|contract| contract.id != *id))
            .expect("A new contract ID is available");
        contracts.push(build(id).map_err(SaveContractError::Invalid)?);
    }
    Ok(())
}
