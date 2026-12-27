use iced::{Color, Theme, theme::Palette};

pub struct RosePine;

impl RosePine {
        pub fn overlay() -> Color {
                Color::from_rgb8(38, 35, 58)
        }

        pub fn muted() -> Color {
                Color::from_rgb8(110, 106, 134)
        }

        pub fn subtle() -> Color {
                Color::from_rgb8(144, 140, 170)
        }

        pub fn highlight_med() -> Color {
                Color::from_rgb8(64, 61, 82)
        }

        pub fn foam() -> Color {
                Color::from_rgb8(156, 207, 216)
        }

        pub fn surface() -> Color {
                Color::from_rgb8(31, 29, 46)
        }

        pub fn gold() -> Color {
                Color::from_rgb8(246, 193, 119)
        }

        pub fn rose() -> Color {
                Color::from_rgb8(235, 188, 186)
        }

        pub fn base() -> Color {
                Color::from_rgb8(25, 23, 36)
        }

        pub fn text() -> Color {
                Color::from_rgb8(224, 222, 244)
        }

        pub fn love() -> Color {
                Color::from_rgb8(235, 111, 146)
        }
}

pub fn rose_pine_theme() -> Theme {
        Theme::custom(
                "Rosé Pine".to_string(),
                Palette {
                        background: RosePine::base(),
                        text: RosePine::text(),
                        primary: RosePine::rose(),
                        success: RosePine::gold(),
                        danger: RosePine::love()
                }
        )
}
