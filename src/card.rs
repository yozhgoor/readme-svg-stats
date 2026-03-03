use std::fmt::{Display, Write};

mod language;
mod repo;
mod resources;
mod user;

pub use language::render_language_card;
pub use repo::render_repo_card;
use resources::get_icon;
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

const XMLNS: &str = "http://www.w3.org/2000/svg";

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

struct TextOptions {
    anchor: &'static str,
    fill: &'static str,
    size: u32,
    bold: bool,
}

struct SvgBuilder {
    buf: String,
    theme: &'static Theme,
}

impl SvgBuilder {
    fn new(width: u32, height: u32, theme: &'static Theme) -> Self {
        let mut buf = String::new();

        write!(
            buf,
            r#"<svg xmlns="{}" width="{1}" height="{2}" viewBox="0 0 {1} {2}">"#,
            XMLNS, width, height,
        )
        .expect("can write buffer");

        write!(
            buf,
            r#"<rect width="{}" height="{}" fill="{}" stroke="{}" stroke-width="1"/>"#,
            width, height, theme.background, theme.border,
        )
        .expect("can write SvgBuilder's buffer");

        Self { buf, theme }
    }

    fn icon(&mut self, name: &str, x: u32, y: u32) {
        let icon = get_icon(name).unwrap_or_default();
        write!(
            self.buf,
            r#"<g transform="translate({}, {})" fill="{}">{}</g>"#,
            x,
            y - 13,
            self.theme.text_muted,
            icon,
        )
        .expect("can write SvgBuilder's buffer");
    }

    fn text(&mut self, content: impl Display, x: u32, y: u32, opts: TextOptions) {
        write!(
            self.buf,
            r#"<text x="{}" y="{}" font-family="{}" font-size="{}""#,
            x, y, FONT_FAMILY, opts.size,
        )
        .expect("can write SvgBuilder's buffer");

        if opts.bold {
            write!(self.buf, r#" font-weight="bold""#,).expect("can write SvgBuilder's buffer");
        }

        if opts.anchor != "start" {
            write!(self.buf, r#" text-anchor="{}""#, opts.anchor,)
                .expect("can write SvgBuilder's buffer");
        }

        write!(self.buf, r#" fill="{}">{}</text>"#, opts.fill, content,)
            .expect("can write SvgBuilder's buffer");
    }

    fn title(&mut self, content: impl Display, x: u32) {
        self.text(
            content,
            x,
            PADDING + FONT_SIZE_TITLE,
            TextOptions {
                anchor: "start",
                fill: self.theme.text_primary,
                size: FONT_SIZE_TITLE,
                bold: true,
            },
        );
    }

    fn accent_title(&mut self, content: impl Display, x: u32, y: u32) {
        self.text(
            content,
            x,
            y,
            TextOptions {
                anchor: "start",
                fill: self.theme.text_accent,
                size: FONT_SIZE_TITLE,
                bold: true,
            },
        );
    }

    fn body_text(&mut self, content: impl Display, x: u32, y: u32) {
        self.text(
            content,
            x,
            y,
            TextOptions {
                anchor: "start",
                fill: self.theme.text_primary,
                size: FONT_SIZE_BODY,
                bold: false,
            },
        );
    }

    fn body_text_right(&mut self, content: impl Display, x: u32, y: u32) {
        self.text(
            content,
            x,
            y,
            TextOptions {
                anchor: "end",
                fill: self.theme.text_primary,
                size: FONT_SIZE_BODY,
                bold: false,
            },
        );
    }

    fn muted_text(&mut self, content: impl Display, x: u32, y: u32) {
        self.text(
            content,
            x,
            y,
            TextOptions {
                anchor: "start",
                fill: self.theme.text_muted,
                size: FONT_SIZE_BODY,
                bold: false,
            },
        );
    }

    fn muted_text_right(&mut self, content: impl Display, x: u32, y: u32) {
        self.text(
            content,
            x,
            y,
            TextOptions {
                anchor: "end",
                fill: self.theme.text_muted,
                size: FONT_SIZE_BODY,
                bold: false,
            },
        );
    }

    fn circle(&mut self, cx: u32, cy: u32, r: u32, fill: &str) {
        write!(
            self.buf,
            r#"<circle cx="{}" cy="{}" r="{}" fill="{}"/>"#,
            cx, cy, r, fill,
        )
        .expect("can write SvgBuilder's buffer");
    }

    fn rect(&mut self, x: u32, y: u32, width: u32, height: u32, rx: u32, fill: &str) {
        write!(
            self.buf,
            r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{}"/>"#,
            x, y, width, height, rx, fill,
        )
        .expect("can write SvgBuilder's buffer");
    }

    fn empty_rect(&mut self, x: u32, y: u32, width: u32, height: u32, rx: u32) {
        let fill = self.theme.border;
        self.rect(x, y, width, height, rx, fill);
    }

    fn open_link(&mut self, href: impl Display) {
        write!(self.buf, r#"<a href="{}">"#, href).expect("can write SvgBuilder's buffer");
    }

    fn close_link(&mut self) {
        self.buf.push_str("</a>");
    }

    fn build(mut self) -> String {
        self.buf.push_str("</svg>");
        self.buf
    }

    fn build_themed(width: u32, height: u32, render: impl Fn(&mut SvgBuilder)) -> String {
        let mut light = SvgBuilder::new(width, height, &LIGHT);
        render(&mut light);
        let light = light.build();

        let mut dark = SvgBuilder::new(width, height, &DARK);
        render(&mut dark);
        let dark = dark.build();

        let xlink = "http://www.w3.org/1999/xlink";

        format!(
            r#"<svg xmlns="{0}" xmlns:xlink="{1}" width="{2}" height="{3}" viewBox="0 0 {2} {3}">
  <style>
    @media (prefers-color-scheme: light) {{ .dark {{ display: none; }} }}
    @media (prefers-color-scheme: dark) {{ .light {{ display: none; }} }}
  </style>
  <g class="light">{4}</g>
  <g class="dark">{5}</g>
</svg>"#,
            XMLNS, xlink, WIDTH, height, light, dark,
        )
    }
}
