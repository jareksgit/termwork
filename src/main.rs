mod app;
mod components;
mod data;
mod domain;
mod features;

fn main() {
    dioxus::launch(app::App);
}
