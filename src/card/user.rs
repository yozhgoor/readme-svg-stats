use super::{
    FONT_SIZE_TITLE, HEADER_HEIGHT, ICON_OFFSET, LINE_HEIGHT, PADDING, Theme, WIDTH, background,
    body_text_right, icon, muted_text, render_with_themes, svg_close, svg_open, title,
};
use crate::github::User;

struct Stat {
    label: &'static str,
    icon: &'static str,
    value: String,
}

impl Stat {
    fn new(label: &'static str, icon: &'static str, value: impl ToString) -> Self {
        Self {
            label,
            icon,
            value: value.to_string(),
        }
    }
}

fn render(user: &User, theme: &Theme) -> (String, u32) {
    let stats = [
        Stat::new("Stars", "star", user.total_stars),
        Stat::new("Issues", "issue-opened", user.total_issues),
        Stat::new("Organizations", "organization", user.org_count),
        Stat::new("Commits", "git-commit", user.total_commits),
        Stat::new("Contributed to", "repo-push", user.contributed_to),
        Stat::new("Pull Requests", "git-pull-request", user.total_prs),
    ];

    let column_width = WIDTH / 2;
    let stat_width = column_width - PADDING - 25 - ICON_OFFSET;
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
    svg.push_str(&icon("person", PADDING, PADDING + FONT_SIZE_TITLE, theme));
    svg.push_str(&title(&title_text, ICON_OFFSET + PADDING, theme));

    for (i, stat) in stats.iter().enumerate() {
        let column = i % 2;
        let row = i / 2;
        let x = PADDING + column as u32 * column_width;
        let y = HEADER_HEIGHT + PADDING + row as u32 * LINE_HEIGHT;
        let value_x = x + stat_width;

        svg.push_str(&icon(stat.icon, x, y, theme));
        svg.push_str(&muted_text(
            &format!("{}:", stat.label),
            x + ICON_OFFSET,
            y,
            theme,
        ));
        svg.push_str(&body_text_right(&stat.value, value_x, y, theme));
    }

    svg.push_str(svg_close());

    (svg, height)
}

pub fn render_user_card(user: &User) -> String {
    render_with_themes(|theme| render(user, theme))
}
