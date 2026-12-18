mod app;
mod components;
mod features;

fn main() {
    dioxus_sdk_storage::set_dir!();
    dioxus::launch(app::App);
}
