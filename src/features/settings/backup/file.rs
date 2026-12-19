use super::data::BackupError;

#[cfg(target_os = "ios")]
pub(super) async fn import_file() -> Result<Option<String>, BackupError> {
    super::ios_file::import_file().await
}

#[cfg(target_arch = "wasm32")]
pub(super) async fn export_file(name: String, content: String) -> Result<bool, BackupError> {
    let download = dioxus::prelude::document::eval(
        r#"
        const [name, content] = await dioxus.recv();
        const url = URL.createObjectURL(new Blob([content], { type: 'application/json' }));
        const link = document.createElement('a');
        link.href = url;
        link.download = name;
        document.body.appendChild(link);
        link.click();
        link.remove();
        setTimeout(() => URL.revokeObjectURL(url), 1000);
        return null;
        "#,
    );
    download
        .send((name, content))
        .map_err(|_| BackupError::File)?;
    download.join::<()>().await.map_err(|_| BackupError::File)?;
    Ok(true)
}

#[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
pub(super) async fn export_file(name: String, content: String) -> Result<bool, BackupError> {
    let file = rfd::AsyncFileDialog::new()
        .set_file_name(name)
        .add_filter("JSON", &["json"])
        .save_file()
        .await;
    let Some(file) = file else {
        return Ok(false);
    };
    file.write(content.as_bytes())
        .await
        .map_err(|_| BackupError::File)?;
    Ok(true)
}

#[cfg(target_os = "ios")]
pub(super) async fn export_file(name: String, content: String) -> Result<bool, BackupError> {
    super::ios_file::export_file(name, content).await
}

#[cfg(target_os = "android")]
pub(super) async fn export_file(name: String, content: String) -> Result<bool, BackupError> {
    super::android_file::export_file(name, content)
        .map(|()| true)
        .map_err(|_| BackupError::File)
}
