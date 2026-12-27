#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(unused_must_use)]

mod core;
mod types;
mod sys;
mod widgets;
mod themes;

use crate::{core::*, themes::{rose_pine_theme}};

fn main() -> iced::Result {
        iced::application("Hyperswitch" , App::update, App::view)
            .theme(|_state| rose_pine_theme())
            .subscription(App::subscribe)
            .run()
}
