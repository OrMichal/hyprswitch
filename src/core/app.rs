use iced::Border;
use iced::Center;
use iced::Length::Fill;
use iced::Subscription;
use iced::Task;
use iced::Theme;
use iced::widget::Container;
use iced::widget::column;
use iced::widget::container;
use iced::widget::row;
use iced::widget::text;
use iced::widget::horizontal_space;
use iced::keyboard::*;
use iced::widget::text_input;

use crate::core::prelude::*;
use crate::core::message_handlers::*;
use crate::sys::get_running_processes;
use crate::themes::RosePine;
use crate::widgets::ProcessList;

const ROW_HEIGHT: f32 = 40.0;
const CHROME_HEIGHT: f32 = 165.0;
pub const SEARCH_ID: &str = "search";

pub struct App {
        search_query: String,
        selected_idx: usize,
        page: usize,
        page_size: usize,
        processes: Vec<Process>,
        err_msg: Option<String>,
}

impl App {
        fn selected_pid(&self) -> Option<PID> {
                self.curr_processes().nth(self.selected_idx).map(|p| p.pid.clone())
        }

        pub fn update(&mut self, message: Message) -> Task<Message> {
                let res = match message {
                        Message::KillSelected => self.kill_process(),
                        Message::FocusSelected => self.focus_selected(),
                        Message::FilterChanged(str) => {
                                self.search_query = str;
                                self.page = 0;
                                self.selected_idx = 0;
                                Task::none()
                        },
                        Message::EscapePressed => {
                                iced::exit()
                        },
                        Message::KeyPressed(key) => {
                                App::update(self,handle_key(key))
                        },
                        Message::IgnoredKey => Task::none(),
                        Message::WindowResized(height) => self.resize(height),
                        Message::NextProcess => self.next_process(),
                        Message::PreviousProcess => self.previous_process(),
                        Message::NextPage => self.next_page(),
                        Message::PreviousPage => self.previous_page(),
                        Message::FilterCut => {
                                self.search_query.pop();
                                self.page = 0;
                                self.selected_idx = 0;
                                Task::none()
                        }
                };

                self.processes = get_running_processes(&self.search_query).unwrap_or(vec![]);
                res
        }

        pub fn view(&self) -> Container<'_, Message> {
                let search = text_input("Search processes…", &self.search_query)
                        .on_input(Message::FilterChanged)
                        .padding([14, 18])
                        .id(text_input::Id::new(SEARCH_ID))
                        .size(18)
                        .style(|_: &Theme, _| text_input::Style {
                                background: iced::Background::Color(RosePine::overlay()),
                                border: Border {
                                        color: RosePine::highlight_med(),
                                        radius: 12.into(),
                                        width: 1.0
                                },
                                icon: RosePine::subtle(),
                                value: RosePine::text(),
                                placeholder: RosePine::muted(),
                                selection: RosePine::highlight_med()
                        });

                let list: iced::Element<'_, Message> = if self.processes.is_empty() {
                        container(text("No matching processes. Try a shorter search.").color(RosePine::subtle()))
                                .center(Fill)
                                .into()
                } else {
                        container(ProcessList(self.curr_processes().collect()).view(self.selected_idx))
                                .height(Fill)
                                .into()
                };

                let pages = self.processes.len().div_ceil(self.page_size).max(1);
                let footer = row![
                        text!("{} processes", self.processes.len()).size(12).color(RosePine::muted()),
                        horizontal_space(),
                        text!("Page {} of {}", self.page + 1, pages).size(12).color(RosePine::muted()),
                        horizontal_space(),
                        text("Esc to close").size(12).color(RosePine::muted()),
                ]
                .align_y(Center)
                .padding([0, 8]);

                let card = container(column![search, list, footer].spacing(12))
                        .padding(14)
                        .height(Fill)
                        .style(|_| container::Style {
                                background: Some(iced::Background::Color(RosePine::surface())),
                                ..Default::default()
                        });

                container(card)
                        .height(Fill)
        }

        pub fn subscribe(&self) -> Subscription<Message> {
                iced::event::listen_with(|event, _status, _window_id| match event {
                        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                                key,
                                ..
                        }) => match key.as_ref() {
                                Key::Named(iced::keyboard::key::Named::Escape) => Some(Message::EscapePressed),
                                _ => Some(Message::KeyPressed(key))
                        },
                        iced::Event::Window(
                                iced::window::Event::Opened { size, .. }
                                | iced::window::Event::Resized(size),
                        ) => Some(Message::WindowResized(size.height)),
                        _ => None
                })
        }

        fn resize(&mut self, height: f32) -> Task<Message> {
                // Remember which process was selected across the new paging
                let absolute = self.page * self.page_size + self.selected_idx;

                let rows = ((height - CHROME_HEIGHT) / ROW_HEIGHT).floor();
                self.page_size = (rows as usize).max(1);
                self.page = absolute / self.page_size;
                self.selected_idx = absolute % self.page_size;

                Task::none()
        }

        pub fn next_process(&mut self) -> Task<Message> {
                if self.selected_idx + 1 < self.curr_processes().count() {
                        self.selected_idx += 1;
                } else if (self.page + 1) * self.page_size < self.processes.len() {
                        self.page += 1;
                        self.selected_idx = 0;
                }

                Task::none()
        }

        pub fn previous_process(&mut self) -> Task<Message> {
                if self.selected_idx > 0 {
                        self.selected_idx -= 1;
                } else if self.page > 0 {
                        self.page -= 1;
                        self.selected_idx = self.page_size - 1;
                }

                Task::none()
        }

        pub fn next_page(&mut self) -> Task<Message> {
                if (self.page + 1) * self.page_size < self.processes.len() {
                        self.page += 1;
                        self.selected_idx = 0;
                }

                Task::none()
        }

        pub fn previous_page(&mut self) -> Task<Message> {
                if self.page > 0 {
                        self.page -= 1;
                        self.selected_idx = 0;
                }

                Task::none()
        }

        pub fn kill_process(&mut self) -> Task<Message> {
                match self.selected_pid() {
                        Some(pid) => match kill_process(pid) {
                                Ok(_) => self.err_msg = None,
                                Err(err) => self.err_msg = Some(err.to_string())
                                },
                        None => self.err_msg = None
                }

                iced::exit()
        }

        pub fn focus_selected(&mut self) -> Task<Message> {
                match self.selected_pid() {
                        Some(pid) => match focus_process(pid) {
                                Ok(_) => self.err_msg = None,
                                Err(e) => self.err_msg = Some(format!("{}", e))
                        },
                        None => self.err_msg = Some(format!("{}", AppError::InvalidOperation))
                }

                iced::exit()
        }

        pub fn curr_processes(&self) -> impl Iterator<Item = &Process> {
                self.processes.iter()
                    .skip(self.page * self.page_size)
                    .take(self.page_size)
        }
}

impl Default for App {
        fn default() -> Self {
                let processes = get_running_processes("").unwrap_or_else(|_| vec![]);

                Self {
                        search_query: "".to_string(),
                        selected_idx: 0,
                        err_msg: None,
                        page: 0,
                        page_size: 10,
                        processes: processes,
                }
        }
}
