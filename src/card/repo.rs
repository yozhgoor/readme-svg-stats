use super::{
    HEADER_HEIGHT, PADDING, Theme, WIDTH, accent_text, background, muted_text,
    render_with_themes, svg_close, svg_open, truncate,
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
    let stats_y = desc_y + MAX_DESC_LINES as u32 * DESC_LINE_HEIGHT + PADDING / 2;
    let height = stats_y + PADDING;

    let mut svg = String::new();
    svg.push_str(&svg_open(WIDTH, height));
    svg.push_str(&background(WIDTH, height, theme));

    let name = if repo.archived {
        format!("{} (archived)", repo.name)
    } else {
        repo.name.clone()
    };
    svg.push_str(&accent_text(&name, PADDING, PADDING + 20, theme));

    for (i, line) in desc_lines.iter().enumerate() {
        let y = desc_y + i as u32 * DESC_LINE_HEIGHT;
        svg.push_str(&muted_text(line, PADDING, y, theme));
    }

    let mut stats = Vec::new();
    if let Some(lang) = repo.primary_language.as_deref() {
        stats.push(lang.to_string());
    }
    stats.push(format!("★ {}", repo.stars));
    stats.push(format!("⑂ {}", repo.forks));
    stats.push(format!("PR {}", repo.open_prs));
    stats.push(format!("I {}", repo.open_issues));

    let column_width = (WIDTH - 2 * PADDING) / stats.len() as u32;
    for (i, stat) in stats.iter().enumerate() {
        let x = PADDING + i as u32 * column_width;
        svg.push_str(&muted_text(stat, x, stats_y, theme));
    }

    svg.push_str(svg_close());

    (svg, height)
}

pub fn render_repo_card(repo: &Repository) -> String {
    render_with_themes(|theme| render(repo, theme))
}
