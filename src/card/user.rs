use super::{
    FONT_SIZE_BODY, HEADER_HEIGHT, LARGE_WIDTH, LINE_HEIGHT, PADDING, Theme, background, body_text,
    muted_text, render_with_themes, svg_close, svg_open, title,
};
use crate::github::User;

struct Stat {
    label: &'static str,
    value: String,
}

impl Stat {
    fn new(label: &'static str, value: impl ToString) -> Self {
        Self {
            label,
            value: value.to_string(),
        }
    }
}

fn render(user: &User, theme: &Theme) -> String {
    let stats = [
        Stat::new("Stars", user.total_stars),
        Stat::new("Commits", user.total_commits),
        Stat::new("Pull Requests", user.total_prs),
        Stat::new("Issues", user.total_issues),
        Stat::new("Contributed to", user.contributed_to),
        Stat::new("Organizations", user.org_count),
    ];

    let rows = (stats.len() as u32).div_ceil(2);
    let height = HEADER_HEIGHT + rows * LINE_HEIGHT + 2 * PADDING;
    let col_width = LARGE_WIDTH / 2;

    let mut svg = String::new();
    svg.push_str(&svg_open(LARGE_WIDTH, height));
    svg.push_str(&background(LARGE_WIDTH, height, theme));

    let display_name = user.name.as_deref().unwrap_or(&user.login);
    svg.push_str(&title(display_name, theme));

    for (i, stat) in stats.iter().enumerate() {
        let col = i % 2;
        let row = i / 2;
        let x = PADDING + col as u32 * col_width;
        let y = HEADER_HEIGHT + PADDING + row as u32 * LINE_HEIGHT;

        svg.push_str(&muted_text(&format!("{}:", stat.label), x, y, theme));
        svg.push_str(&body_text(
            &stat.value,
            x + label_width(stat.label),
            y,
            theme,
        ));
    }

    svg.push_str(svg_close());
    svg
}

fn label_width(label: &str) -> u32 {
    (label.len() as u32 + 2) * FONT_SIZE_BODY * 6 / 10
}

pub fn render_user_card(user: &User) -> String {
    render_with_themes(|theme| render(user, theme))
}
