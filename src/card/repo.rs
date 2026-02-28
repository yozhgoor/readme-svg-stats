use super::{
    HEADER_HEIGHT, LINE_HEIGHT, PADDING, SMALL_WIDTH, Theme, accent_text, background, muted_text,
    render_with_themes, svg_close, svg_open, truncate,
};
use crate::github::Repository;

const MAX_CHARS: usize = 55;
const MAX_DESC_LINES: usize = 2;

fn render(repo: &Repository, theme: &Theme) -> String {
    let desc_lines = repo
        .description
        .as_deref()
        .map(|d| truncate(d, MAX_CHARS, MAX_DESC_LINES))
        .unwrap_or_default();

    let height = HEADER_HEIGHT + desc_lines.len() as u32 * LINE_HEIGHT + LINE_HEIGHT + 2 * PADDING;

    let mut svg = String::new();
    svg.push_str(&svg_open(SMALL_WIDTH, height));
    svg.push_str(&background(SMALL_WIDTH, height, theme));

    let name = if repo.archived {
        format!("{} (archived)", repo.name)
    } else {
        repo.name.clone()
    };
    svg.push_str(&accent_text(&name, PADDING, PADDING + 20, theme));

    for (i, line) in desc_lines.iter().enumerate() {
        let y = HEADER_HEIGHT + PADDING + i as u32 * LINE_HEIGHT;
        svg.push_str(&muted_text(line, PADDING, y, theme));
    }

    let stats_y = HEADER_HEIGHT + PADDING + desc_lines.len() as u32 * LINE_HEIGHT + LINE_HEIGHT;
    let mut stats = Vec::new();
    if let Some(lang) = repo.primary_language.as_deref() {
        stats.push(lang.to_string());
    }
    stats.push(format!("★ {}", repo.stars));
    stats.push(format!("⑂ {}", repo.forks));
    stats.push(format!("PR {}", repo.open_prs));
    stats.push(format!("I {}", repo.open_issues));

    let col_width = (SMALL_WIDTH - 2 * PADDING) / stats.len() as u32;
    for (i, stat) in stats.iter().enumerate() {
        let x = PADDING + i as u32 * col_width;
        svg.push_str(&muted_text(stat, x, stats_y, theme));
    }

    svg.push_str(svg_close());
    svg
}

pub fn render_repo_card(repo: &Repository) -> String {
    render_with_themes(|theme| render(repo, theme))
}
