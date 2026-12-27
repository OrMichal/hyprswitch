use iced::keyboard::Key;

#[derive(Debug, Clone)]
pub enum Message {
        KillSelected,
        FocusSelected,
        FilterChanged(String),
        FilterCut,
        KeyPressed(Key),
        EscapePressed,
        NextProcess,
        NextPage,
        PreviousPage,
        PreviousProcess,
        IgnoredKey,
        WindowResized(f32)
}
