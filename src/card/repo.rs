use super::resources::get_lang_color;
use super::{
    CIRCLE_RADIUS, FONT_SIZE_BODY, FONT_SIZE_TITLE, HEADER_HEIGHT, ICON_GAP, ICON_OFFSET, PADDING,
    SvgBuilder,
};
use crate::github::Repository;

const MAX_CHARS: usize = 55;
const MAX_DESC_LINES: usize = 2;
const DESC_LINE_HEIGHT: u32 = 18;
const REPO_WIDTH: u32 = 400;
const STAT_DIGIT_COUNT: u32 = 5;
const STAT_WIDTH: u32 = FONT_SIZE_BODY * 6 / 10;
const STAT_VALUE_WIDTH: u32 = STAT_DIGIT_COUNT * STAT_WIDTH;
const STAT_BLOCK_WIDTH: u32 = ICON_OFFSET + STAT_VALUE_WIDTH + ICON_GAP;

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
        svg.accent_title(&repo.name, PADDING + ICON_OFFSET, PADDING + FONT_SIZE_TITLE)?;

        for (i, line) in desc_lines.iter().enumerate() {
            let y = desc_y + desc_offset + i as u32 * DESC_LINE_HEIGHT;
            svg.body_text(line, PADDING, y)?;
        }

        let mut stats: Vec<(&str, String)> = Vec::new();
        for (icon, value) in [
            ("star", repo.stars),
            ("repo-forked", repo.forks),
            ("git-pull-request", repo.open_prs),
            ("issue-opened", repo.open_issues),
        ] {
            if let Some(v) = value {
                stats.push((icon, v.to_string()));
            }
        }

        let mut x = PADDING;
        if let Some(lang) = repo.primary_language.as_deref() {
            let color = get_lang_color(lang);
            svg.circle(
                x + CIRCLE_RADIUS,
                stats_y - CIRCLE_RADIUS,
                CIRCLE_RADIUS,
                color,
            )?;
            svg.body_text(lang, x + CIRCLE_RADIUS * 2 + ICON_GAP, stats_y)?;

            let lang_width = (lang.len() as u32 * STAT_WIDTH) + CIRCLE_RADIUS * 2 + ICON_GAP;
            x += lang_width + ICON_GAP * 2;
        }

        for (kind, value) in stats.iter() {
            svg.icon(kind, x, stats_y)?;
            svg.body_text(value, x + ICON_OFFSET, stats_y)?;
            x += STAT_BLOCK_WIDTH;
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
