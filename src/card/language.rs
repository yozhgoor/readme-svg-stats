use super::{
    HEADER_HEIGHT, LARGE_WIDTH, LINE_HEIGHT, PADDING, Theme, background, body_text,
    muted_text_right, render_with_themes, svg_close, svg_open, title,
};
use crate::github::User;

fn render(user: &User, theme: &Theme) -> String {
    let total_bytes: u64 = user.languages.iter().map(|l| l.bytes).sum();

    let mut languages = user.languages.iter().collect::<Vec<_>>();
    languages.sort_by(|a, b| b.bytes.cmp(&a.bytes));

    let height = HEADER_HEIGHT + languages.len() as u32 * LINE_HEIGHT + 2 * PADDING;

    let mut svg = String::new();
    svg.push_str(&svg_open(LARGE_WIDTH, height));
    svg.push_str(&background(LARGE_WIDTH, height, theme));
    svg.push_str(&title("Languages", theme));

    for (i, lang) in languages.iter().enumerate() {
        let y = HEADER_HEIGHT + PADDING + i as u32 * LINE_HEIGHT;
        let percentage = lang.bytes as f64 / total_bytes as f64 * 100.0;

        svg.push_str(&body_text(&lang.name, PADDING, y, theme));
        svg.push_str(&muted_text_right(
            &format!("{:.1}%", percentage),
            LARGE_WIDTH - PADDING,
            y,
            theme,
        ));
    }

    svg.push_str(svg_close());
    svg
}

pub fn render_language_card(user: &User) -> String {
    render_with_themes(|theme| render(user, theme))
}
