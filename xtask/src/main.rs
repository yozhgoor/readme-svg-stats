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
    let mut body = String::new();

    for name in &[USER, LANG] {
        if dir.join(name).exists() {
            body.push_str(&format!(
                r#"<div class="large">{}</div>"#,
                embed_svg(dir, name)?,
            ));
        }
    }

    let mut repo_cards: Vec<String> = fs::read_dir(dir)
        .context("failed to read `target/cards`")?
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            if name.ends_with(".svg") && name != USER && name != LANG {
                Some(name)
            } else {
                None
            }
        })
        .collect();
    repo_cards.sort();

    let mut i = repo_cards.iter().peekable();
    while i.peek().is_some() {
        body.push_str(r#"<div class="row">"#);
        for _ in 0..2 {
            if let Some(name) = i.next() {
                body.push_str(&format!(
                    r#"<div class="small">{}</div>"#,
                    embed_svg(dir, name)?,
                ));
            }
        }
        body.push_str("</div>");
    }

    let css = r#"body {
  font-family: sans-serif;
  background: #0d1117;
  color: #e6edf3;
  max-width: 940px;
  margin: 0 auto;
  padding: 20px;
}
.large { margin-bottom: 16px; }
.large svg { width: 100%; }
.row {
  display: flex;
  gap: 16px;
  margin-bottom: 16px;
}
.small { flex: 1; }
.small svg { width: 100%; }
"#;

    let html = r#"<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="UTF-8"/>
    <title>readme-stats preview</title>
    <link rel="stylesheet" href="preview.css"/>
  </head>
  <body>
    BODY
  </body>
</html>"#
        .replace("BODY", &body);

    fs::write(dir.join("preview.css"), css).context("failed to write preview.css")?;
    fs::write(dir.join("index.html"), html).context("failed to write index.html")?;

    Ok(())
}

fn embed_svg(dir: &Path, name: &str) -> Result<String> {
    let content =
        fs::read_to_string(dir.join(name)).with_context(|| format!("failed to read `{}`", name))?;
    Ok(content)
}

fn serve(dir: &Path) -> Result<()> {
    let addr = "0.0.0.0:8080";
    let server = Server::http(addr).map_err(|e| anyhow::anyhow!("{e}"))?;
    println!("Preview available at http://localhost:8080");

    for request in server.incoming_requests() {
        let url = request.url().to_string();
        let filename = url.trim_start_matches('/');
        let filename = if filename.is_empty() {
            "index.html"
        } else {
            filename
        };
        let path = dir.join(filename);

        let response = if path.exists() {
            let content = fs::read(&path).unwrap_or_default();
            let content_type = if filename.ends_with(".svg") {
                "image/svg+xml"
            } else if filename.ends_with(".css") {
                "text/css"
            } else {
                "text/html; charset=utf-8"
            };
            Response::from_data(content)
                .with_header(tiny_http::Header::from_bytes("Content-Type", content_type).unwrap())
        } else {
            Response::from_string("404 Not Found")
                .with_status_code(404)
                .with_header(tiny_http::Header::from_bytes("Content-Type", "text/plain").unwrap())
        };

        let _ = request.respond(response);
    }

    Ok(())
}
