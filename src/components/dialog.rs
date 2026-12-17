use dioxus::prelude::*;

#[component]
pub fn Dialog(
    title_id: &'static str,
    header: Element,
    content: Element,
    footer: Element,
    is_closing: bool,
    on_dismiss: EventHandler<()>,
    on_close_animation_end: EventHandler<()>,
) -> Element {
    let dialog_id = format!("{title_id}-dialog");
    let mount_dialog = format!(
        "const dialog = document.getElementById({dialog_id:?});\n{}",
        include_str!("dialog_drag.js")
    );

    rsx! {
        dialog {
            id: dialog_id,
            class: if is_closing { "Dialog closing" } else { "Dialog" },
            aria_modal: "true",
            aria_labelledby: title_id,
            onmounted: move |_| {
                document::eval(&mount_dialog);
            },
            onkeydown: move |event| {
                if event.key() == Key::Escape {
                    event.prevent_default();
                    on_dismiss.call(());
                }
            },
            oncancel: move |event| {
                event.prevent_default();
                on_dismiss.call(());
            },
            onclick: move |_| on_dismiss.call(()),
            section {
                class: "Dialog__sheet",
                onclick: move |event| event.stop_propagation(),
                onanimationend: move |event| {
                    if event.animation_name() == "DialogSlideDown" {
                        on_close_animation_end.call(());
                    }
                },
                header {
                    tabindex: "-1",
                    autofocus: true,
                    button {
                        class: "Dialog__grab",
                        r#type: "button",
                        aria_label: "Dialog schließen",
                        disabled: is_closing,
                        onclick: move |_| on_dismiss.call(()),
                        span { class: "Dialog__grabHandle", aria_hidden: "true" }
                    }
                    {header}
                }
                div { class: "Dialog__content",
                    {content}
                }
                footer { class: "Dialog__footer",
                    {footer}
                }
            }
        }
    }
}
