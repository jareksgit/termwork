use chrono::NaiveDate;
use dioxus::prelude::*;
use dioxus_sdk_storage::{use_storage, LocalStorage, SessionStorage, StorageBacking};

use super::{
    edit::ContractDraft,
    mock::seed_contracts,
    models::{today, Contract},
};

const CONTRACTS_KEY: &str = "termwork.contracts.v2";
const DRAFT_KEY: &str = "termwork.contract-draft.v2";
const MOCK_DRAFT_KEY: &str = "termwork.mock-contract-draft.v2";
const PAYMENT_METHODS_KEY: &str = "termwork.payment-methods.v1";

#[derive(Clone, Copy)]
pub(crate) struct ContractStore {
    current_date: Signal<NaiveDate>,
    mock_mode: Signal<bool>,
    saved_contracts: Signal<Vec<Contract>>,
    mock_contracts: Signal<Vec<Contract>>,
    saved_draft: Signal<ContractDraft>,
    mock_draft: Signal<ContractDraft>,
    saved_payment_methods: Signal<Vec<String>>,
    mock_payment_methods: Signal<Vec<String>>,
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
    let mock_mode = use_signal(|| false);
    let saved_contracts = use_signal(|| {
        LocalStorage::get::<Vec<Contract>>(&CONTRACTS_KEY.to_string()).unwrap_or_default()
    });
    let mock_contracts = use_signal(seed_contracts);
    let saved_payment_methods = use_signal(|| remember_saved_payment_methods(&saved_contracts.peek(), None));
    let mock_payment_methods = use_signal(|| {
        let mut methods = Vec::new();
        remember_contract_payment_methods(&mut methods, &mock_contracts.peek());
        methods
    });
    let saved_draft =
        use_storage::<SessionStorage, _>(DRAFT_KEY.to_string(), ContractDraft::default);
    let mock_draft =
        use_storage::<SessionStorage, _>(MOCK_DRAFT_KEY.to_string(), ContractDraft::default);

    use_context_provider(|| ContractStore {
        current_date,
        mock_mode,
        saved_contracts,
        mock_contracts,
        saved_draft,
        mock_draft,
        saved_payment_methods,
        mock_payment_methods,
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
        if !enabled {
            let contracts: Vec<Contract> = LocalStorage::get(&CONTRACTS_KEY.to_string()).unwrap_or_default();
            self.saved_payment_methods.set(remember_saved_payment_methods(&contracts, None));
            self.saved_contracts.set(contracts);
        }
        self.mock_mode.set(enabled);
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

    pub(crate) fn payment_methods(self) -> Vec<String> {
        if self.uses_mock_data() {
            (self.mock_payment_methods)()
        } else {
            (self.saved_payment_methods)()
        }
    }

    pub(crate) fn backup_data(self) -> Option<(Vec<Contract>, Vec<String>)> {
        if self.uses_mock_data() {
            return None;
        }
        let contracts = LocalStorage::get(&CONTRACTS_KEY.to_string())
            .unwrap_or_else(|| (self.saved_contracts)());
        let mut methods = LocalStorage::get(&PAYMENT_METHODS_KEY.to_string())
            .unwrap_or_else(|| (self.saved_payment_methods)());
        remember_contract_payment_methods(&mut methods, &contracts);
        Some((contracts, methods))
    }

    pub(crate) fn replace_backup_data(
        mut self,
        contracts: Vec<Contract>,
        payment_methods: Vec<String>,
    ) -> bool {
        if self.uses_mock_data() {
            return false;
        }
        let mut methods = Vec::new();
        for method in payment_methods {
            remember_payment_method(&mut methods, &method);
        }
        remember_contract_payment_methods(&mut methods, &contracts);
        LocalStorage::set(CONTRACTS_KEY.to_string(), &contracts);
        LocalStorage::set(PAYMENT_METHODS_KEY.to_string(), &methods);
        self.saved_contracts.set(contracts);
        self.saved_payment_methods.set(methods);
        true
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
        payment_method: &str,
        build: impl FnOnce(String) -> Result<Contract, E>,
    ) -> Result<(), SaveContractError<E>> {
        if self.uses_mock_data() {
            let mut contracts = self.mock_contracts.read().clone();
            save_contract(&mut contracts, id, build)?;
            {
                let mut methods = self.mock_payment_methods.write();
                remember_contract_payment_methods(&mut methods, &contracts);
                remember_payment_method(&mut methods, payment_method);
            }
            self.mock_contracts.set(contracts);
        } else {
            let key = CONTRACTS_KEY.to_string();
            let mut contracts = LocalStorage::get(&key).unwrap_or_else(|| (self.saved_contracts)());
            save_contract(&mut contracts, id, build)?;
            LocalStorage::set(key, &contracts);
            self.saved_payment_methods.set(remember_saved_payment_methods(&contracts, Some(payment_method)));
            self.saved_contracts.set(contracts);
        }
        Ok(())
    }
}

fn remember_payment_method(methods: &mut Vec<String>, method: &str) {
    let method = method.trim();
    if method.is_empty() {
        return;
    }
    let normalized = method.to_lowercase();
    if methods.iter().all(|known| known.to_lowercase() != normalized) {
        methods.push(method.to_string());
    }
}

fn remember_contract_payment_methods(methods: &mut Vec<String>, contracts: &[Contract]) {
    for contract in contracts {
        for schedule in &contract.billing_schedules.billing_schedules {
            if let Some(method) = schedule.payment_method.as_deref() {
                remember_payment_method(methods, method);
            }
        }
    }
}

fn remember_saved_payment_methods(contracts: &[Contract], payment_method: Option<&str>) -> Vec<String> {
    let key = PAYMENT_METHODS_KEY.to_string();
    let mut methods: Vec<String> = LocalStorage::get(&key).unwrap_or_default();
    let previous_count = methods.len();
    remember_contract_payment_methods(&mut methods, contracts);
    if let Some(method) = payment_method {
        remember_payment_method(&mut methods, method);
    }
    if previous_count != methods.len() {
        LocalStorage::set(key, &methods);
    }
    methods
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
