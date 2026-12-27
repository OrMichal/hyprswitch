use iced::widget::{Column};

use crate::core::{Process,Message};

#[derive(Debug, Clone)]
pub struct ProcessList<'a>(pub Vec<&'a Process>);

impl<'a> ProcessList<'a> {
        pub fn view(self, selected_idx: usize) -> Column<'a, Message> {
                Column::new()
                    .push(Process::head_view())
                    .extend(self.0.iter().map(|p| p.view(self.0[selected_idx].pid).into()))
        }
}
