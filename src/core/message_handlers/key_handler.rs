use iced::keyboard::{Key::Named, key};
use crate::core::Message;


pub fn handle_key(key: iced::keyboard::Key) -> Message {
        match key.as_ref() {
                Named(key::Named::ArrowDown) => Message::NextProcess,
                Named(key::Named::ArrowUp) => Message::PreviousProcess,
                Named(key::Named::ArrowLeft) => Message::PreviousPage,
                Named(key::Named::ArrowRight) => Message::NextPage,
                Named(key::Named::Backspace) => Message::FilterCut,
                Named(key::Named::Enter) => Message::FocusSelected,
                Named(key::Named::Delete) => Message::KillSelected,
                _ => Message::IgnoredKey
        }
}
