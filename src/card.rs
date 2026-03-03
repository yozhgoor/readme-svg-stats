mod language;
mod repo;
mod resources;
mod user;

pub use language::render_language_card;
pub use repo::render_repo_card;
pub use user::render_user_card;

const WIDTH: u32 = 440;
const PADDING: u32 = 12;
const LINE_HEIGHT: u32 = 22;
const HEADER_HEIGHT: u32 = 50;

const FONT_FAMILY: &str = "Liberation Sans";
const FONT_SIZE_TITLE: u32 = 18;
const FONT_SIZE_BODY: u32 = 14;

const ICON_SIZE: u32 = 16;
const ICON_GAP: u32 = 6;
const ICON_OFFSET: u32 = ICON_SIZE + ICON_GAP;

const CIRCLE_RADIUS: u32 = 5;

#[derive(Debug)]
struct Theme {
    background: &'static str,
    border: &'static str,
    text_primary: &'static str,
    text_muted: &'static str,
    text_accent: &'static str,
}

const DARK: Theme = Theme {
    background: "#161b22",
    border: "#30363d",
    text_primary: "#e6edf3",
    text_muted: "#7d8590",
    text_accent: "#2f81f7",
};

const LIGHT: Theme = Theme {
    background: "#ffffff",
    border: "#d0d7de",
    text_primary: "#1f2328",
    text_muted: "#636c76",
    text_accent: "#0969da",
};

fn svg_open(width: u32, height: u32) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{0}" height="{1}" viewBox="0 0 {0} {1}">"#,
        width, height,
    )
}

fn svg_close() -> &'static str {
    "</svg>"
}

fn background(width: u32, height: u32, theme: &Theme) -> String {
    format!(
        r#"<rect width="{}" height="{}" fill="{}" stroke="{}" stroke-width="1"/>"#,
        width, height, theme.background, theme.border,
    )
}

fn title(text: &str, x: u32, theme: &Theme) -> String {
    format!(
        r#"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="bold" fill="{}">{}</text>"#,
        x,
        PADDING + FONT_SIZE_TITLE,
        FONT_FAMILY,
        FONT_SIZE_TITLE,
        theme.text_primary,
        text,
    )
}

fn body_text(text: &str, x: u32, y: u32, theme: &Theme) -> String {
    format!(
        r#"<text x="{}" y="{}" font-family="{}" font-size="{}" fill="{}">{}</text>"#,
        x, y, FONT_FAMILY, FONT_SIZE_BODY, theme.text_primary, text,
    )
}

fn body_text_right(text: &str, x: u32, y: u32, theme: &Theme) -> String {
    format!(
        r#"<text x="{}" y="{}" font-family="{}" font-size="{}" text-anchor="end" fill="{}">{}</text>"#,
        x, y, FONT_FAMILY, FONT_SIZE_BODY, theme.text_primary, text,
    )
}

fn muted_text(text: &str, x: u32, y: u32, theme: &Theme) -> String {
    format!(
        r#"<text x="{}" y="{}" font-family="{}" font-size="{}" fill="{}">{}</text>"#,
        x, y, FONT_FAMILY, FONT_SIZE_BODY, theme.text_muted, text,
    )
}

fn muted_text_right(text: &str, x: u32, y: u32, theme: &Theme) -> String {
    format!(
        r#"<text x="{}" y="{}" font-family="{}" font-size="{}" text-anchor="end" fill="{}">{}</text>"#,
        x, y, FONT_FAMILY, FONT_SIZE_BODY, theme.text_muted, text,
    )
}

fn accent_text(text: &str, x: u32, y: u32, theme: &Theme) -> String {
    format!(
        r#"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="bold" fill="{}">{}</text>"#,
        x, y, FONT_FAMILY, FONT_SIZE_TITLE, theme.text_accent, text,
    )
}

fn truncate(text: &str, max_chars: usize, max_lines: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut remaining = text;

    while !remaining.is_empty() && lines.len() < max_lines {
        if remaining.len() <= max_chars {
            lines.push(remaining.to_string());
            break;
        }
        let break_at = remaining[..max_chars].rfind(' ').unwrap_or(max_chars);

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

fn icon(name: &str, x: u32, y: u32, theme: &Theme) -> String {
    let svg = resources::get_icon(name).unwrap_or_default();
    format!(
        r#"<g transform="translate({}, {})" fill="{}">{}</g>"#,
        x,
        y - 13,
        theme.text_muted,
        svg,
    )
}

fn render_with_themes(render: impl Fn(&Theme) -> (String, u32)) -> String {
    let (light, height) = render(&LIGHT);
    let (dark, _) = render(&DARK);

    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{WIDTH}" height="{height}" viewBox="0 0 {WIDTH} {height}">
  <style>
    @media (prefers-color-scheme: light) {{ .dark {{ display: none; }} }}
    @media (prefers-color-scheme: dark) {{ .light {{ display: none; }} }}
  </style>
  <g class="light">{light}</g>
  <g class="dark">{dark}</g>
</svg>"#,
    )
}
