use super::{FONT_SIZE_TITLE, HEADER_HEIGHT, ICON_OFFSET, LINE_HEIGHT, PADDING, SvgBuilder, WIDTH};
use crate::config::UserConfig;
use crate::github::User;

const STAT_VALUE_WIDTH: u32 = 25;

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

pub fn render_user_card(user: &User, config: &UserConfig) -> String {
    let mut stats = Vec::new();

    if config.show_stars {
        stats.push(Stat::new("Stars", "star", user.total_stars));
    }
    if config.show_issues {
        stats.push(Stat::new("Issues", "issue-opened", user.total_issues));
    }
    if config.show_commits {
        stats.push(Stat::new("Commits", "git-commit", user.total_commits));
    }
    if config.show_prs {
        stats.push(Stat::new(
            "Pull Requests",
            "git-pull-request",
            user.total_prs,
        ));
    }
    if config.show_contributed_to {
        stats.push(Stat::new(
            "Contributed to",
            "repo-push",
            user.contributed_to,
        ));
    }
    if config.show_organizations {
        stats.push(Stat::new("Organizations", "organization", user.org_count));
    }

    let column_width = WIDTH / 2;
    let stat_width = column_width - PADDING - STAT_VALUE_WIDTH - ICON_OFFSET;
    let rows = (stats.len() as u32).div_ceil(2);
    let height = HEADER_HEIGHT + rows * LINE_HEIGHT + PADDING;

    let display_name = user.name.as_deref().unwrap_or(&user.login);
    let full_title = format!("{}'s stats", display_name);
    let title_text = if full_title.len() as u32 * FONT_SIZE_TITLE * 6 / 10 <= WIDTH - 2 * PADDING {
        full_title
    } else {
        display_name.to_string()
    };

    SvgBuilder::build_themed(WIDTH, height, |svg| {
        svg.icon("person", PADDING, PADDING + FONT_SIZE_TITLE)?;
        svg.title(&title_text, ICON_OFFSET + PADDING)?;

        for (i, stat) in stats.iter().enumerate() {
            let column = i % 2;
            let row = i / 2;
            let x = PADDING + column as u32 * column_width;
            let y = HEADER_HEIGHT + PADDING + row as u32 * LINE_HEIGHT;
            let value_x = x + stat_width;

            svg.icon(stat.icon, x, y)?;
            svg.muted_text(format_args!("{}:", stat.label), x + ICON_OFFSET, y)?;
            svg.body_text_right(&stat.value, value_x, y)?;
        }

        Ok(())
    })
}
