use iced::widget::{
    button, column, container, pick_list, row, svg, text, text_input, Button, Container, Text,
};
use iced::{color, Alignment, Border, Color, Element, Font, Length, Theme};

use crate::{icon_paths, Message};

pub const REGULAR: Font = Font::with_name("Source Sans 3");
pub const SEMIBOLD: Font = Font {
    weight: iced::font::Weight::Semibold,
    ..REGULAR
};
pub const BOLD: Font = Font {
    weight: iced::font::Weight::Bold,
    ..REGULAR
};
pub const FONTS: [&[u8]; 3] = [
    include_bytes!("../assets/source-sans-3-regular.ttf"),
    include_bytes!("../assets/source-sans-3-semibold.ttf"),
    include_bytes!("../assets/source-sans-3-bold.ttf"),
];

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub rail: Color,
    pub paper: Color,
    pub ink: Color,
    pub muted: Color,
    pub border: Color,
    pub accent: Color,
    pub tint: Color,
    pub danger: Color,
}

pub const LIGHT: Palette = Palette {
    bg: color!(0xf7f6f1),
    rail: color!(0xf1efe7),
    paper: color!(0xfdfcf8),
    ink: color!(0x192e27),
    muted: color!(0x58685e),
    border: color!(0xe4e2d8),
    accent: color!(0x245b4c),
    tint: color!(0xe5ece1),
    danger: color!(0x9b402e),
};
pub const DARK: Palette = Palette {
    bg: color!(0x151d19),
    rail: color!(0x18231e),
    paper: color!(0x1e2922),
    ink: color!(0xf1f0e6),
    muted: color!(0xb2bfb2),
    border: color!(0x354238),
    accent: color!(0xa5ceb9),
    tint: color!(0x2c4034),
    danger: color!(0xefac9a),
};

pub fn palette(theme: &Theme) -> Palette {
    if theme.palette().background == DARK.bg {
        DARK
    } else {
        LIGHT
    }
}

pub fn theme(p: Palette) -> Theme {
    Theme::custom(
        "Mizan".into(),
        iced::theme::Palette {
            background: p.bg,
            text: p.ink,
            primary: p.accent,
            success: p.accent,
            danger: p.danger,
        },
    )
}

pub fn icon<'a>(name: &str, size: f32, color: Color) -> svg::Svg<'a> {
    let path = icon_paths::path(name);
    let xml = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"><path d="{path}"/></svg>"#
    );
    svg(svg::Handle::from_memory(xml.into_bytes()))
        .width(size)
        .height(size)
        .style(move |_, _| svg::Style { color: Some(color) })
}

pub fn badge<'a>(name: &str, p: Palette) -> Container<'a, Message> {
    container(icon(name, 17., p.accent))
        .center(34)
        .style(move |_| box_style(p.tint, Color::TRANSPARENT, 10.))
}

pub fn title<'a>(label: impl iced::widget::text::IntoFragment<'a>) -> Text<'a> {
    text(label).size(46).font(BOLD)
}

pub fn section<'a>(label: impl iced::widget::text::IntoFragment<'a>) -> Text<'a> {
    text(label).size(22).font(SEMIBOLD)
}

pub fn box_style(fill: Color, border: Color, radius: f32) -> container::Style {
    let line = if border == Color::TRANSPARENT { 0. } else { 1. };
    container::Style::default().background(fill).border(Border {
        color: border,
        width: line,
        radius: radius.into(),
    })
}

pub fn panel_surface(theme: &Theme) -> container::Style {
    let colors = palette(theme);
    box_style(colors.paper, colors.border, 13.)
}

pub fn panel<'a>(
    label: &'a str,
    action: Option<Element<'a, Message>>,
    body: impl Into<Element<'a, Message>>,
) -> Container<'a, Message> {
    let mut header = row![section(label).width(Length::Fill)].align_y(Alignment::Center);
    if let Some(action) = action {
        header = header.push(action);
    }
    container(column![header, body.into()].spacing(13))
        .padding([18, 21])
        .width(Length::Fill)
        .style(panel_surface)
}

pub fn primary<'a>(content: impl Into<Element<'a, Message>>) -> Button<'a, Message> {
    button(content).padding([11, 14]).style(|theme, status| {
        let p = palette(theme);
        let fill = if status == button::Status::Hovered {
            if p.bg == DARK.bg {
                color!(0xc0decc)
            } else {
                color!(0x184436)
            }
        } else {
            p.accent
        };
        button::Style {
            background: Some(fill.into()),
            text_color: p.paper,
            border: Border {
                radius: 9.into(),
                ..Border::default()
            },
            ..button::Style::default()
        }
    })
}

pub fn secondary<'a>(content: impl Into<Element<'a, Message>>) -> Button<'a, Message> {
    button(content).padding([9, 13]).style(|theme, status| {
        let p = palette(theme);
        button::Style {
            background: Some(
                if status == button::Status::Hovered {
                    p.tint
                } else {
                    p.paper
                }
                .into(),
            ),
            text_color: p.ink,
            border: Border {
                radius: 9.into(),
                color: p.border,
                width: 1.,
            },
            ..button::Style::default()
        }
    })
}

pub fn segment(label: &'static str, selected: bool, action: Message) -> Button<'static, Message> {
    button(container(text(label).font(SEMIBOLD).size(15)).center_x(Length::Fill))
        .padding([9, 12])
        .width(Length::Fill)
        .style(move |theme, state| {
            let p = palette(theme);
            button::Style {
                background: (selected || state == button::Status::Hovered).then_some(p.tint.into()),
                text_color: if selected { p.accent } else { p.muted },
                border: iced::border::rounded(7),
                ..button::Style::default()
            }
        })
        .on_press(action)
}

pub fn link<'a>(label: &'a str, action: Message) -> Element<'a, Message> {
    button(text(label).font(SEMIBOLD).size(15))
        .padding(3)
        .style(|theme, status| {
            let p = palette(theme);
            button::Style {
                background: (status == button::Status::Hovered).then_some(p.tint.into()),
                text_color: p.accent,
                border: Border {
                    radius: 6.into(),
                    ..Border::default()
                },
                ..button::Style::default()
            }
        })
        .on_press(action)
        .into()
}

pub fn nav<'a>(
    label: &'a str,
    glyph: &str,
    selected: bool,
    action: Message,
    p: Palette,
) -> Button<'a, Message> {
    let font = if selected { BOLD } else { SEMIBOLD };
    let color = if selected { p.accent } else { p.muted };
    button(
        row![icon(glyph, 18., color), text(label).font(font).size(16)]
            .spacing(11)
            .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([12, 12])
    .style(move |_, status| button::Style {
        background: (selected || status == button::Status::Hovered).then_some(p.tint.into()),
        text_color: color,
        border: Border {
            radius: 9.into(),
            ..Border::default()
        },
        ..button::Style::default()
    })
    .on_press(action)
}

pub fn field(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let p = palette(theme);
    let mut style = text_input::default(theme, status);
    style.background = p.paper.into();
    style.border = Border {
        radius: 9.into(),
        color: if status == text_input::Status::Focused {
            p.accent
        } else {
            p.border
        },
        width: 1.,
    };
    style.placeholder = p.muted;
    style
}

pub fn select(theme: &Theme, _status: pick_list::Status) -> pick_list::Style {
    let p = palette(theme);
    pick_list::Style {
        background: p.paper.into(),
        text_color: p.ink,
        handle_color: p.muted,
        placeholder_color: p.muted,
        border: Border {
            radius: 9.into(),
            color: p.border,
            width: 1.,
        },
    }
}

pub fn divider<'a>(color: Color) -> Element<'a, Message> {
    container(iced::widget::Space::with_height(1))
        .width(Length::Fill)
        .style(move |_| box_style(color, Color::TRANSPARENT, 0.))
        .into()
}
