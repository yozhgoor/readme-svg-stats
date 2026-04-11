use super::resources::get_lang_color;
use super::{
    CIRCLE_RADIUS, FONT_SIZE_TITLE, HEADER_HEIGHT, ICON_GAP, ICON_OFFSET, PADDING, SvgBuilder,
};
use crate::github::Repository;

const MAX_CHARS: usize = 55;
const MAX_DESC_LINES: usize = 2;
const DESC_LINE_HEIGHT: u32 = 18;
const REPO_WIDTH: u32 = 360;

pub fn render_repo_card(repo: &Repository) -> String {
    let desc_lines = repo
        .description
        .as_deref()
        .map(|d| truncate(d, MAX_CHARS, MAX_DESC_LINES))
        .unwrap_or_default();

    let desc_y = HEADER_HEIGHT + PADDING / 2;
    let desc_offset = if desc_lines.len() == 1 {
        DESC_LINE_HEIGHT / 2
    } else {
        0
    };
    let stats_y = desc_y + MAX_DESC_LINES as u32 * DESC_LINE_HEIGHT + PADDING;
    let height = stats_y + PADDING;

    SvgBuilder::build_themed(REPO_WIDTH, height, |svg| {
        let repo_icon = if repo.archived { "archive" } else { "repo" };
        svg.icon(repo_icon, PADDING, PADDING + FONT_SIZE_TITLE)?;
        svg.open_link(&repo.url)?;
        svg.accent_title(&repo.name, PADDING + ICON_OFFSET, PADDING + FONT_SIZE_TITLE)?;
        svg.close_link()?;

        for (i, line) in desc_lines.iter().enumerate() {
            let y = desc_y + desc_offset + i as u32 * DESC_LINE_HEIGHT;
            svg.body_text(line, PADDING, y)?;
        }

        let mut columns: Vec<(&str, String)> = Vec::new();

        if let Some(lang) = repo.primary_language.as_deref() {
            columns.push(("lang", lang.to_string()));
        }
        for (icon, value) in [
            ("star", repo.stars),
            ("repo-forked", repo.forks),
            ("git-pull-request", repo.open_prs),
            ("issue-opened", repo.open_issues),
        ] {
            if let Some(v) = value {
                columns.push((icon, v.to_string()));
            }
        }

        let column_width = if columns.is_empty() {
            0
        } else {
            (REPO_WIDTH - 2 * PADDING) / columns.len() as u32
        };

        for (i, (kind, value)) in columns.iter().enumerate() {
            let x = PADDING + i as u32 * column_width;
            if *kind == "lang" {
                let color = get_lang_color(value);
                svg.circle(
                    x + CIRCLE_RADIUS,
                    stats_y - CIRCLE_RADIUS,
                    CIRCLE_RADIUS,
                    color,
                )?;
                svg.body_text(value, x + CIRCLE_RADIUS * 2 + ICON_GAP, stats_y)?;
            } else {
                svg.icon(kind, x, stats_y)?;
                svg.body_text(value, x + ICON_OFFSET, stats_y)?;
            }
        }

        Ok(())
    })
}

fn truncate(text: &str, max_chars: usize, max_lines: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut remaining = text;

    while !remaining.is_empty() && lines.len() < max_lines {
        if remaining.len() <= max_chars {
            lines.push(remaining.to_string());
            break;
        }

        let break_at = remaining[..max_chars]
            .rfind(' ')
            .or_else(|| remaining[max_chars..].find(' ').map(|i| max_chars + i))
            .unwrap_or(remaining.len());

        let (line, rest) = remaining.split_at(break_at);
        remaining = rest.trim_start();

        if lines.len() + 1 == max_lines && !remaining.is_empty() {
            lines.push(format!("{}...", line.trim_end()));
        } else {
            lines.push(line.trim_end().to_string());
        }
    }

    lines
}
