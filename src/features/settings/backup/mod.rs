#[cfg(target_os = "android")]
mod android_file;
mod data;
mod file;
#[cfg(target_os = "ios")]
mod ios_file;
mod view;

pub(super) use view::DataManagement;
