use std::str::FromStr;
use iced::widget::{Container, Space, container, row, text};
use iced::{Background, Border, Center, Fill, Font, font};

use crate::core::prelude::*;
use crate::themes::RosePine;
use crate::types::{ParseError};

#[derive(Clone,Debug)]
pub struct Process {
        pub pid: PID,
        pub name: String,
}

impl Process {
        pub fn new(pid: PID, name: &str) -> Self {
                Self {pid, name: name.to_string()}
        }

        pub fn head_view() -> Container<'static, Message> {
                let label = |s: &'static str| text(s).size(12).color(RosePine::muted());

                container(
                        row![
                                Space::with_width(3),
                                label("PID").width(70),
                                label("Process"),
                        ]
                        .spacing(14)
                )
                .width(Fill)
                .padding([2, 12])
        }

        pub fn view(&self, selected_pid: PID) -> Container<'_, Message> {
                let selected = selected_pid.clone().value() == self.pid.clone().value();

                let marker = container(Space::new(3, 18)).style(move |_| container::Style {
                        background: selected.then(|| Background::Color(RosePine::rose())),
                        border: Border { radius: 2.into(), ..Default::default() },
                        ..Default::default()
                });

                let name_font = Font {
                        weight: if selected { font::Weight::Semibold } else { font::Weight::Normal },
                        ..Font::DEFAULT
                };

                container(
                        row![
                                marker,
                                text!("{}", self.pid.clone().value())
                                        .width(70)
                                        .size(14)
                                        .font(Font::MONOSPACE)
                                        .color(if selected { RosePine::foam() } else { RosePine::muted() }),
                                text!("{}", self.name)
                                        .width(Fill)
                                        .size(17)
                                        .font(name_font)
                                        .wrapping(text::Wrapping::None)
                                        .color(if selected { RosePine::text() } else { RosePine::subtle() }),
                        ]
                        .spacing(14)
                        .align_y(Center)
                )
                .width(Fill)
                .padding([9, 12])
                .clip(true)
                .style(move |_| container::Style {
                        background: selected.then(|| Background::Color(RosePine::overlay())),
                        border: Border { radius: 10.into(), ..Default::default() },
                        ..Default::default()
                })
        }
}

impl FromStr for Process {
        type Err = ParseError;
        fn from_str(s: &str) -> Result<Self, Self::Err> {
                let parts: Vec<&str> = s.split(" ").collect();

                if parts.len() != 2 {
                        return Err(ParseError::InvalidInput);
                }

                let pid: PID = parts[0].parse()?;
                let name = parts[1];

                Ok(Process::new(pid, name))
        }
}
