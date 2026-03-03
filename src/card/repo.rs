use super::{
    CIRCLE_RADIUS, HEADER_HEIGHT, ICON_GAP, ICON_OFFSET, PADDING, Theme, WIDTH, accent_text,
    background, body_text, icon, render_with_themes, resources, svg_close, svg_open,
    truncate,
};
use crate::github::Repository;

const MAX_CHARS: usize = 55;
const MAX_DESC_LINES: usize = 2;
const DESC_LINE_HEIGHT: u32 = 18;

fn render(repo: &Repository, theme: &Theme) -> (String, u32) {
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

    let mut svg = String::new();
    svg.push_str(&svg_open(WIDTH, height));
    svg.push_str(&background(WIDTH, height, theme));

    let repo_icon = if repo.archived { "archive" } else { "repo" };
    svg.push_str(&icon(repo_icon, PADDING, PADDING + 20, theme));
    svg.push_str(&format!(r#"<a href="{}">"#, repo.url));
    svg.push_str(&accent_text(
        &repo.name,
        PADDING + ICON_OFFSET,
        PADDING + 20,
        theme,
    ));
    svg.push_str("</a>");

    for (i, line) in desc_lines.iter().enumerate() {
        let y = desc_y + desc_offset + i as u32 * DESC_LINE_HEIGHT;
        svg.push_str(&body_text(line, PADDING, y, theme));
    }

    let column_width = (WIDTH - 2 * PADDING) / 5;
    let mut column = 0u32;

    if let Some(lang) = repo.primary_language.as_deref() {
        let color = resources::get_lang_color(lang).unwrap_or(theme.text_muted);
        let x = PADDING + column * column_width;
        svg.push_str(&format!(
            r#"<circle cx="{}" cy="{}" r="{}" fill="{}"/>"#,
            x + CIRCLE_RADIUS,
            stats_y - CIRCLE_RADIUS,
            CIRCLE_RADIUS,
            color,
        ));
        svg.push_str(&body_text(
            lang,
            x + CIRCLE_RADIUS * 2 + ICON_GAP,
            stats_y,
            theme,
        ));
        column += 1;
    }

    for (icon_name, value) in [
        ("star", repo.stars),
        ("repo-forked", repo.forks),
        ("git-pull-request", repo.open_prs),
        ("issue-opened", repo.open_issues),
    ] {
        let x = PADDING + column * column_width;
        svg.push_str(&icon(icon_name, x, stats_y, theme));
        svg.push_str(&body_text(
            &value.to_string(),
            x + ICON_OFFSET,
            stats_y,
            theme,
        ));
        column += 1;
    }

    svg.push_str(svg_close());
    (svg, height)
}

pub fn render_repo_card(repo: &Repository) -> String {
    render_with_themes(|theme| render(repo, theme))
}
