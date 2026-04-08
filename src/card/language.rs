use super::resources::get_lang_color;
use super::{
    CIRCLE_RADIUS, FONT_SIZE_BODY, HEADER_HEIGHT, ICON_OFFSET, LINE_HEIGHT, PADDING, SvgBuilder,
    WIDTH,
};
use crate::github::Language;

const BAR_HEIGHT: u32 = 8;
const BAR_RADIUS: u32 = 4;
const CIRCLE_GAP: u32 = 6;
const PERCENTAGE_WIDTH: u32 = 50;

pub fn render_language_card(languages: &[Language]) -> String {
    let total_bytes: u64 = languages.iter().map(|l| l.bytes).sum();

    let mut languages = languages.iter().collect::<Vec<_>>();
    languages.sort_by(|a, b| b.bytes.cmp(&a.bytes));

    let max_name_width = languages
        .iter()
        .map(|l| l.name.len() as u32 * FONT_SIZE_BODY * 6 / 10)
        .max()
        .unwrap_or(0);

    let bar_x = PADDING + CIRCLE_RADIUS * 2 + CIRCLE_GAP + max_name_width + CIRCLE_GAP;
    let bar_width = WIDTH.saturating_sub(bar_x + PADDING + PERCENTAGE_WIDTH);
    let height = HEADER_HEIGHT + languages.len() as u32 * LINE_HEIGHT + PADDING;

    SvgBuilder::build_themed(WIDTH, height, |svg| {
        svg.icon("code", PADDING, PADDING + FONT_SIZE_BODY + 2)?;
        svg.title("Languages", PADDING + ICON_OFFSET)?;

        for (i, lang) in languages.iter().enumerate() {
            let y = HEADER_HEIGHT + PADDING / 2 + i as u32 * LINE_HEIGHT;
            let percentage = if total_bytes == 0 {
                0.0
            } else {
                lang.bytes as f64 / total_bytes as f64
            };
            let color = get_lang_color(&lang.name);
            let filled_width = (bar_width as f64 * percentage).round() as u32;

            svg.circle(
                PADDING + CIRCLE_RADIUS,
                y - CIRCLE_RADIUS,
                CIRCLE_RADIUS,
                color,
            )?;
            svg.body_text(&lang.name, PADDING + CIRCLE_RADIUS * 2 + CIRCLE_GAP, y)?;
            svg.empty_rect(bar_x, y - BAR_HEIGHT, bar_width, BAR_HEIGHT, BAR_RADIUS)?;

            if filled_width > 0 {
                svg.rect(
                    bar_x,
                    y - BAR_HEIGHT,
                    filled_width,
                    BAR_HEIGHT,
                    BAR_RADIUS,
                    color,
                )?;
            }

            svg.muted_text_right(
                format_args!("{:.1}%", percentage * 100.0),
                WIDTH - PADDING,
                y,
            )?;
        }

        Ok(())
    })
}
