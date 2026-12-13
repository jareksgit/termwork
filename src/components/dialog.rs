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
    let show_modal = format!("document.getElementById({dialog_id:?})?.showModal();");

    rsx! {
        dialog {
            id: dialog_id,
            class: if is_closing { "Dialog closing" } else { "Dialog" },
            aria_modal: "true",
            aria_labelledby: title_id,
            onmounted: move |_| {
                document::eval(&show_modal);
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
                    div { class: "Dialog__grab",
                        span { class: "Dialog__grabHandle" }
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

#[derive(Clone, Copy, Default, PartialEq)]
pub enum DialogState {
    #[default]
    Closed,
    Open,
    Closing,
}
