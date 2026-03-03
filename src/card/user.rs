use super::{
    FONT_SIZE_TITLE, HEADER_HEIGHT, LINE_HEIGHT, PADDING, Theme, WIDTH, background,
    body_text_right, muted_text, render_with_themes, svg_close, svg_open, title,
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

fn render(user: &User, theme: &Theme) -> (String, u32) {
    let stats = [
        Stat::new("Stars", user.total_stars),
        Stat::new("Commits", user.total_commits),
        Stat::new("Pull Requests", user.total_prs),
        Stat::new("Issues", user.total_issues),
        Stat::new("Contributed to", user.contributed_to),
        Stat::new("Organizations", user.org_count),
    ];

    let column_width = WIDTH / 2;
    let stat_width = column_width - PADDING - 35;
    let rows = (stats.len() as u32).div_ceil(2);
    let height = HEADER_HEIGHT + rows * LINE_HEIGHT + PADDING;

    let mut svg = String::new();
    svg.push_str(&svg_open(WIDTH, height));
    svg.push_str(&background(WIDTH, height, theme));

    let display_name = user.name.as_deref().unwrap_or(&user.login);
    let full_title = format!("{}'s stats", display_name);
    let title_text = if full_title.len() as u32 * FONT_SIZE_TITLE * 6 / 10 <= WIDTH - 2 * PADDING {
        full_title
    } else {
        display_name.to_string()
    };
    svg.push_str(&title(&title_text, theme));

    for (i, stat) in stats.iter().enumerate() {
        let column = i % 2;
        let row = i / 2;
        let x = PADDING + column as u32 * column_width;
        let y = HEADER_HEIGHT + PADDING + row as u32 * LINE_HEIGHT;
        let value_x = x + stat_width;

        svg.push_str(&muted_text(&format!("{}:", stat.label), x, y, theme));
        svg.push_str(&body_text_right(&stat.value, value_x, y, theme));
    }

    svg.push_str(svg_close());

    (svg, height)
}

pub fn render_user_card(user: &User) -> String {
    render_with_themes(|theme| render(user, theme))
}
