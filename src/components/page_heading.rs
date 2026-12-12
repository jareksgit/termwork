use dioxus::prelude::*;

#[component]
pub fn PageHeading(title: String, subtitle: String) -> Element {
    rsx! {
        div { class: "PageHeading",
            h1 { "{title}" }
            p { "{subtitle}" }
        }
    }
}
