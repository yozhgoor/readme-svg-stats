use anyhow::{Context, Result, bail};
use std::{fs, path::Path, process::Command};
use tiny_http::{Response, Server};

const USER: &str = "user.svg";
const LANG: &str = "languages.svg";

fn main() -> Result<()> {
    let card_dir = Path::new("target/cards");
    if !card_dir.exists() {
        generate_cards()?;
    }
    generate_files(card_dir)?;
    serve(card_dir)
}

fn generate_cards() -> Result<()> {
    let status = Command::new("cargo")
        .arg("run")
        .status()
        .context("failed to run readme-stats")?;

    if !status.success() {
        bail!("readme-stats exited with status {}", status);
    }

    Ok(())
}

fn generate_files(dir: &Path) -> Result<()> {
    let mut repo_svgs: Vec<String> = fs::read_dir(dir)
        .context("failed to read `target/cards`")?
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.ends_with(".svg").then_some(name)
        })
        .collect();
    repo_svgs.sort();

    let mut index_body = String::new();

    for name in &[USER, LANG] {
        let name = name.to_string();
        if repo_svgs.contains(&name) {
            index_body.push_str(&format!(
                r#"<div class="large">{}</div>"#,
                embed_svg(dir, &name)?,
            ));
        }
    }

    let repo_only: Vec<&String> = repo_svgs
        .iter()
        .filter(|n| n.as_str() != USER && n.as_str() != LANG)
        .collect();

    let mut chunks = repo_only.chunks(2).peekable();
    while chunks.peek().is_some() {
        index_body.push_str(r#"<div class="row">"#);
        for name in chunks.next().unwrap() {
            index_body.push_str(&format!(
                r#"<div class="small">{}</div>"#,
                embed_svg(dir, name)?,
            ));
        }
        index_body.push_str("</div>");
    }

    fs::write(dir.join("index.html"), build_index_html(&index_body))
        .context("failed to write `index.html`")?;

    for name in &repo_svgs {
        let html_name = name.replace(".svg", ".html");
        fs::write(dir.join(&html_name), build_card_html(name, dir)?)
            .with_context(|| format!("failed to write {}", html_name))?;
    }

    Ok(())
}

fn build_card_html(name: &str, dir: &Path) -> Result<String> {
    let css = r#"body {
  margin: 0;
  padding: 20px;
}
[data-theme="dark"]  body { background: #0d1117; color: #e6edf3; }
[data-theme="light"] body { background: #ffffff; color: #1f2328; }
svg { max-width: 900px; width: 100%; }"#;

    Ok(build_html(name, css, &embed_svg(dir, name)?))
}

fn build_index_html(body: &str) -> String {
    let css = r#"body {
  font-family: sans-serif;
  max-width: 940px;
  margin: 0 auto;
  padding: 20px;
}
[data-theme="dark"]  body { background: #0d1117; color: #e6edf3; }
[data-theme="light"] body { background: #ffffff; color: #1f2328; }
.large { margin-bottom: 16px; }
.large svg { width: 100%; }
.row { display: flex; gap: 16px; margin-bottom: 16px; }
.small { flex: 1; }
.small svg { width: 100%; }"#;

    build_html("readme-stats preview", css, body)
}

fn build_html(title: &str, css: &str, body: &str) -> String {
    let theme_init = r#"<script>
  (function() {
    var t = localStorage.getItem('theme') || 'dark';
    document.documentElement.dataset.theme = t;
  })();
</script>"#;

    let theme_override_css = r#"
  [data-theme="light"] .dark  { display: none; }
  [data-theme="light"] .light { display: inline; }
  [data-theme="dark"]  .light { display: none; }
  [data-theme="dark"]  .dark  { display: inline; }
  #theme-toggle {
    position: fixed;
    top: 12px;
    right: 16px;
    padding: 6px 14px;
    border: 1px solid #666;
    border-radius: 6px;
    background: transparent;
    color: inherit;
    cursor: pointer;
    font-size: 13px;
  }"#;

    let theme_toggle = r#"<button id="theme-toggle" onclick="
  var next = document.documentElement.dataset.theme === 'light' ? 'dark' : 'light';
  document.documentElement.dataset.theme = next;
  localStorage.setItem('theme', next);
  this.textContent = next === 'light' ? '🌙 Dark' : '☀️ Light';
"></button>
<script>
  document.getElementById('theme-toggle').textContent =
    (localStorage.getItem('theme') || 'dark') === 'light' ? '🌙 Dark' : '☀️ Light';
</script>"#;

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="UTF-8"/>
    <title>{title}</title>
    {theme_init}
    <style>{css}{theme_override_css}</style>
  </head>
  <body>
    {theme_toggle}
    {body}
  </body>
</html>"#,
        title = title,
        theme_init = theme_init,
        css = css,
        theme_override_css = theme_override_css,
        theme_toggle = theme_toggle,
        body = body,
    )
}

fn embed_svg(dir: &Path, name: &str) -> Result<String> {
    fs::read_to_string(dir.join(name)).with_context(|| format!("failed to read `{}`", name))
}

fn serve(dir: &Path) -> Result<()> {
    let addr = "0.0.0.0:8080";
    let server = Server::http(addr).map_err(|e| anyhow::anyhow!("{e}"))?;
    println!("Preview available at http://localhost:8080");

    for request in server.incoming_requests() {
        let url = request.url().to_string();
        let raw = url.trim_start_matches('/');

        let filename = if raw.is_empty() {
            "index.html".to_string()
        } else if raw.contains('.') {
            raw.to_string()
        } else {
            format!("{}.html", raw)
        };

        let path = dir.join(&filename);

        let response = if path.exists() {
            let content = fs::read(&path).unwrap_or_default();
            let content_type = if filename.ends_with(".css") {
                "text/css"
            } else {
                "text/html; charset=utf-8"
            };
            Response::from_data(content)
                .with_header(tiny_http::Header::from_bytes("Content-Type", content_type).unwrap())
        } else {
            Response::from_string("404 Not Found")
                .with_status_code(404)
                .with_header(
                    tiny_http::Header::from_bytes("Content-Type", "text/plain").unwrap(),
                )
        };

        let _ = request.respond(response);
    }

    Ok(())
}
