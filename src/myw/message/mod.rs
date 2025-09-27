use dioxus::prelude::*;
pub fn info(str: String) {
    let mut messages = consume_context::<Signal<Vec<super::MessageItem>>>();
    messages.write().push(super::MessageItem {
        t: super::MessageType::WARNING,
        m: str,
        pin: false,
    });
}
pub fn error(str: String) {
    let mut messages = consume_context::<Signal<Vec<super::MessageItem>>>();
    messages.write().push(super::MessageItem {
        t: super::MessageType::ERROR,
        m: str,
        pin: false,
    });
}

pub fn warn(str: String) {
    let mut messages = consume_context::<Signal<Vec<super::MessageItem>>>();
    messages.write().push(super::MessageItem {
        t: super::MessageType::ERROR,
        m: str,
        pin: false,
    });
}
