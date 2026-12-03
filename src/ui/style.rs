use iced::widget::{button, container, pick_list, text_input, Button, Container, Text};
use iced::{color, Border, Color, Element, Font, Theme};

pub const HEADING: Font = Font {
    weight: iced::font::Weight::Semibold,
    ..Font::DEFAULT
};

#[derive(Clone, Copy)]
pub struct Colors {
    pub background: Color,
    pub sidebar: Color,
    pub surface: Color,
    pub raised: Color,
    pub border: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub secondary: Color,
    pub danger: Color,
}

impl Colors {
    pub fn new(light: bool) -> Self {
        if light {
            Self {
                background: color!(0xf3f5f2),
                sidebar: color!(0xe9ede7),
                surface: color!(0xffffff),
                raised: color!(0xe9eee7),
                border: color!(0xd5ddd4),
                text: color!(0x17211b),
                muted: color!(0x536457),
                accent: color!(0x30663a),
                on_accent: Color::WHITE,
                secondary: color!(0x405ebb),
                danger: color!(0xa32b37),
            }
        } else {
            Self {
                background: color!(0x101318),
                sidebar: color!(0x15191f),
                surface: color!(0x1a2028),
                raised: color!(0x262e39),
                border: color!(0x323b48),
                text: color!(0xf0f3f6),
                muted: color!(0xa2afbe),
                accent: color!(0xc4f389),
                on_accent: color!(0x192519),
                secondary: color!(0x97b3ff),
                danger: color!(0xff9eaa),
            }
        }
    }

    pub fn theme(self) -> Theme {
        Theme::custom(
            "LinuxBooster".into(),
            iced::theme::Palette {
                background: self.background,
                text: self.text,
                primary: self.accent,
                success: self.accent,
                danger: self.danger,
            },
        )
    }

    pub fn muted<'a>(self, value: impl iced::widget::text::IntoFragment<'a>) -> Text<'a> {
        iced::widget::text(value).size(14).color(self.muted)
    }

    pub fn panel<'a, M: 'a>(self, content: impl Into<Element<'a, M>>) -> Container<'a, M> {
        container(content).style(move |_| {
            container::Style::default()
                .background(self.surface)
                .border(rounded_border(self.border, 14))
        })
    }

    pub fn action<'a, M: Clone + 'a>(
        self,
        label: &'a str,
        message: M,
        primary: bool,
    ) -> Button<'a, M> {
        button(iced::widget::text(label).font(HEADING).size(14))
            .padding([10, 14])
            .on_press(message)
            .style(move |_, status| {
                let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
                let mut style = button::Style::default();
                if primary {
                    style.text_color = self.on_accent;
                    style.background = Some(
                        self.accent
                            .scale_alpha(if hovered { 0.86 } else { 1.0 })
                            .into(),
                    );
                    style.border.radius = 8.into();
                } else {
                    style.text_color = self.text;
                    style.background =
                        Some(if hovered { self.raised } else { self.surface }.into());
                    style.border = rounded_border(self.border, 8);
                }
                style
            })
    }

    pub fn pick_style(self, status: pick_list::Status) -> pick_list::Style {
        let emphasized = matches!(
            status,
            pick_list::Status::Hovered | pick_list::Status::Opened
        );
        pick_list::Style {
            background: self.background.into(),
            border: rounded_border(if emphasized { self.accent } else { self.border }, 8),
            text_color: self.text,
            placeholder_color: self.muted,
            handle_color: self.muted,
        }
    }

    pub fn search_style(self, status: text_input::Status) -> text_input::Style {
        let border_color = if matches!(status, text_input::Status::Focused) {
            self.accent
        } else {
            self.border
        };
        text_input::Style {
            background: self.surface.into(),
            border: rounded_border(border_color, 8),
            icon: self.muted,
            placeholder: self.muted,
            value: self.text,
            selection: self.accent.scale_alpha(0.30),
        }
    }
}

pub fn rounded_border(color: Color, radius: u16) -> Border {
    Border {
        color,
        width: 1.0,
        radius: radius.into(),
    }
}
