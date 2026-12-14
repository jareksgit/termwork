mod app;
mod components;
mod domain;
mod features;

fn main() {
    dioxus_sdk_storage::set_dir!();
    dioxus::launch(app::App);
}
