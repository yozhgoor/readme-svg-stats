use super::resources;
use super::{
    FONT_SIZE_BODY, HEADER_HEIGHT, ICON_OFFSET, LINE_HEIGHT, PADDING, Theme, WIDTH, background,
    body_text, icon, muted_text_right, render_with_themes, svg_close, svg_open, title,
};
use crate::github::User;

const BAR_HEIGHT: u32 = 8;
const BAR_RADIUS: u32 = 4;
const CIRCLE_RADIUS: u32 = 5;
const CIRCLE_GAP: u32 = 6;
const PERCENTAGE_WIDTH: u32 = 50;

fn render(user: &User, theme: &Theme) -> (String, u32) {
    let total_bytes: u64 = user.languages.iter().map(|l| l.bytes).sum();

    let mut languages = user.languages.iter().collect::<Vec<_>>();
    languages.sort_by(|a, b| b.bytes.cmp(&a.bytes));

    let max_name_width = languages
        .iter()
        .map(|l| l.name.len() as u32 * FONT_SIZE_BODY * 6 / 10)
        .max()
        .unwrap_or(0);

    let bar_x = PADDING + CIRCLE_RADIUS * 2 + CIRCLE_GAP + max_name_width + CIRCLE_GAP;
    let bar_width = WIDTH - bar_x - PADDING - PERCENTAGE_WIDTH;

    let height = HEADER_HEIGHT + languages.len() as u32 * LINE_HEIGHT + PADDING;

    let mut svg = String::new();
    svg.push_str(&svg_open(WIDTH, height));
    svg.push_str(&background(WIDTH, height, theme));
    svg.push_str(&icon("code", PADDING, PADDING + 16, theme));
    svg.push_str(&title("Languages", PADDING + ICON_OFFSET, theme));

    for (i, lang) in languages.iter().enumerate() {
        let y = HEADER_HEIGHT + PADDING / 2 + i as u32 * LINE_HEIGHT;
        let percentage = lang.bytes as f64 / total_bytes as f64;
        let color = resources::get_lang_color(&lang.name).unwrap_or(theme.text_muted);
        let filled_width = (bar_width as f64 * percentage).round() as u32;

        svg.push_str(&format!(
            r#"<circle cx="{}" cy="{}" r="{}" fill="{}"/>"#,
            PADDING + CIRCLE_RADIUS,
            y - CIRCLE_RADIUS,
            CIRCLE_RADIUS,
            color,
        ));
        svg.push_str(&body_text(
            &lang.name,
            PADDING + CIRCLE_RADIUS * 2 + CIRCLE_GAP,
            y,
            theme,
        ));
        svg.push_str(&format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{}"/>"#,
            bar_x,
            y - BAR_HEIGHT,
            bar_width,
            BAR_HEIGHT,
            BAR_RADIUS,
            theme.border,
        ));
        if filled_width > 0 {
            svg.push_str(&format!(
                r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{}"/>"#,
                bar_x,
                y - BAR_HEIGHT,
                filled_width,
                BAR_HEIGHT,
                BAR_RADIUS,
                color,
            ));
        }
        svg.push_str(&muted_text_right(
            &format!("{:.1}%", percentage * 100.0),
            WIDTH - PADDING,
            y,
            theme,
        ));
    }

    svg.push_str(svg_close());

    (svg, height)
}

pub fn render_language_card(user: &User) -> String {
    render_with_themes(|theme| render(user, theme))
}
