use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{
    app::AppContext,
    components::{Button, ButtonVariant},
    features::contracts::store::ContractStore,
};

use super::{
    data::{Backup, BackupError, ImportMode},
    file::export_file,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Feedback {
    Exported,
    Imported,
    Error(BackupError),
}

impl Feedback {
    fn label(self) -> String {
        match self {
            Self::Exported => t!("backup-exported"),
            Self::Imported => t!("backup-imported"),
            Self::Error(BackupError::Invalid) => t!("backup-invalid"),
            Self::Error(BackupError::Version) => t!("backup-version"),
            Self::Error(BackupError::File) => t!("backup-file-error"),
            Self::Error(BackupError::Demo) => t!("backup-demo-disabled"),
        }
    }
}

#[component]
pub(in crate::features::settings) fn DataManagement() -> Element {
    let store = use_context::<ContractStore>();
    let app = use_context::<AppContext>();
    let mut pending = use_signal(|| None::<Backup>);
    let mut busy = use_signal(|| false);
    let mut feedback = use_signal(|| None::<Feedback>);
    let demo = store.uses_mock_data();

    use_effect(move || {
        if store.uses_mock_data() {
            pending.set(None);
            feedback.set(None);
        }
    });

    let on_read = use_callback(move |result: Result<String, BackupError>| {
        if store.uses_mock_data() {
            pending.set(None);
            return;
        }
        feedback.set(None);
        match result.and_then(|content| Backup::decode(&content)) {
            Ok(backup) => pending.set(Some(backup)),
            Err(error) => {
                pending.set(None);
                feedback.set(Some(Feedback::Error(error)));
            }
        }
    });

    let import = use_callback(move |mode: ImportMode| {
        if busy() || store.uses_mock_data() {
            return;
        }
        if let Some(backup) = pending.write().take() {
            let result = backup.apply(mode, store, app);
            feedback.set(Some(match result {
                Ok(()) => Feedback::Imported,
                Err(error) => Feedback::Error(error),
            }));
        }
    });

    let contract_count = pending.read().as_ref().map(Backup::contract_count);
    let disabled = demo || busy();

    rsx! {
        section { class: "SettingsView__section",
            div { class: "SettingsView__sectionHeading",
                h2 { {t!("backup-heading")} }
                p { {t!("backup-help")} }
            }
            div { class: "SettingsView__backupActions",
                Button {
                    variant: ButtonVariant::Soft,
                    disabled,
                    onclick: move |_| async move {
                        if busy() || store.uses_mock_data() {
                            return;
                        }
                        busy.set(true);
                        feedback.set(None);
                        let result = match Backup::capture(store, app).and_then(|backup| backup.encode()) {
                            Ok(content) => export_file(
                                format!("termwork-backup-{}.json", chrono::Local::now().format("%Y-%m-%d_%H-%M-%S")),
                                content,
                            ).await,
                            Err(error) => Err(error),
                        };
                        busy.set(false);
                        if !store.uses_mock_data() {
                            feedback.set(match result {
                                Ok(true) => Some(Feedback::Exported),
                                Ok(false) => None,
                                Err(error) => Some(Feedback::Error(error)),
                            });
                        }
                    },
                    {t!("backup-export")}
                }
                ImportFile { disabled, busy, on_read }
            }
            if demo {
                p { class: "SettingsView__backupHelp", {t!("backup-demo-disabled")} }
            } else {
                if let Some(count) = contract_count {
                    div { class: "SettingsView__backupImport",
                        div { class: "SettingsView__sectionHeading",
                            h2 { {t!("backup-import-options")} }
                            p { {t!("backup-contract-count", count: count as u64)} }
                        }
                        p { class: "SettingsView__backupHelp", {t!("backup-settings-help")} }
                        p { class: "SettingsView__backupHelp", {t!("backup-merge-help")} }
                        Button {
                            variant: ButtonVariant::Primary,
                            disabled,
                            onclick: move |_| import.call(ImportMode::Merge),
                            {t!("backup-merge")}
                        }
                        p { class: "SettingsView__backupHelp", {t!("backup-restore-help")} }
                        Button {
                            variant: ButtonVariant::Soft,
                            disabled,
                            onclick: move |_| import.call(ImportMode::Restore),
                            {t!("backup-restore")}
                        }
                        Button {
                            variant: ButtonVariant::Soft,
                            disabled,
                            onclick: move |_| pending.set(None),
                            {t!("cancel")}
                        }
                    }
                }
                if let Some(status) = feedback() {
                    p {
                        class: "SettingsView__backupHelp",
                        role: "status",
                        {status.label()}
                    }
                }
            }
        }
    }
}

#[cfg(target_os = "ios")]
#[component]
fn ImportFile(
    disabled: bool,
    busy: Signal<bool>,
    on_read: EventHandler<Result<String, BackupError>>,
) -> Element {
    let store = use_context::<ContractStore>();
    rsx! {
        Button {
            variant: ButtonVariant::Soft,
            disabled,
            onclick: move |_| async move {
                if busy() || store.uses_mock_data() {
                    return;
                }
                busy.set(true);
                let result = super::file::import_file().await;
                busy.set(false);
                match result {
                    Ok(Some(content)) => on_read.call(Ok(content)),
                    Ok(None) => {},
                    Err(error) => on_read.call(Err(error)),
                }
            },
            {t!("backup-import")}
        }
    }
}

#[cfg(not(target_os = "ios"))]
#[component]
fn ImportFile(
    disabled: bool,
    busy: Signal<bool>,
    on_read: EventHandler<Result<String, BackupError>>,
) -> Element {
    let store = use_context::<ContractStore>();
    rsx! {
        label { class: "Button Button--soft SettingsView__filePicker",
            class: if disabled { "SettingsView__filePicker--disabled" },
            {t!("backup-import")}
            input {
                id: "settings-backup-file",
                name: "backup",
                r#type: "file",
                accept: ".json,application/json",
                disabled,
                aria_label: t!("backup-import"),
                onchange: move |event| async move {
                    if cfg!(target_os = "android") || busy() || store.uses_mock_data() {
                        return;
                    }
                    let Some(file) = event.files().into_iter().next() else {
                        return;
                    };
                    busy.set(true);
                    let result = file.read_string().await.map_err(|_| BackupError::File);
                    let _ = document::eval("document.getElementById('settings-backup-file').value = ''; return null;").join::<()>().await;
                    busy.set(false);
                    on_read.call(result);
                },
                onmounted: move |_| {
                    #[cfg(target_os = "android")]
                    {
                        // Dioxus Desktop's file dialog interception has no Android implementation.
                        // Let the Android WebView open its own document picker and read the selected file.
                        let mut reader = document::eval(r#"
                            const input = document.getElementById('settings-backup-file');
                            input.addEventListener('click', event => event.stopPropagation());
                            input.addEventListener('change', async event => {
                                event.stopPropagation();
                                const file = input.files[0];
                                if (!file) return;
                                input.value = '';
                                try { dioxus.send(await file.text()); }
                                catch (_) { dioxus.send(null); }
                            });
                            await new Promise(() => {});
                        "#);
                        spawn(async move {
                            while let Ok(content) = reader.recv::<Option<String>>().await {
                                if !store.uses_mock_data() && !busy() {
                                    on_read.call(content.ok_or(BackupError::File));
                                }
                            }
                        });
                    }
                },
            }
        }
    }
}
