use dioxus::prelude::*;

#[component]
pub fn ViewHeading(
    #[props(into)] title: String,
    #[props(into)] subtitle: Option<String>,
    title_id: Option<&'static str>,
    leading: Option<Element>,
    action: Option<Element>,
) -> Element {
    rsx! {
        div { class: "ViewHeading",
            if let Some(leading) = leading {
                div { class: "ViewHeading__leading", {leading} }
            }
            div { class: "ViewHeading__titleRow",
                h1 { id: title_id, "{title}" }
                if let Some(action) = action {
                    {action}
                }
            }
            if let Some(subtitle) = subtitle {
                p { "{subtitle}" }
            }
        }
    }
}
