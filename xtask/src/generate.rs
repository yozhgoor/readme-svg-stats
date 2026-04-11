use anyhow::{Context, Result, bail};
use std::{fs, path::Path, process::Command};

use readme_svg_stats::{Config, User, generate_cards as render_cards};

pub fn generate_cards(path: &Path) -> Result<()> {
    if !path.exists() {
        let status = Command::new("cargo")
            .args(["run", "--", "--out-dir", "target/cards"])
            .status()
            .context("failed to run readme-stats")?;

        if !status.success() {
            bail!("readme-stats exited with status {}", status);
        }
    }

    Ok(())
}

pub fn generate_mock_cards(profile: &str, out_dir: &Path) -> Result<()> {
    let profile_dir = Path::new("xtask/mock").join(profile);

    if !profile_dir.exists() {
        bail!(
            "mock profile `{}` not found at `{}`",
            profile,
            profile_dir.display()
        );
    }

    let config = Config::get(Some(&profile_dir.join("readme_stats.toml")))?;
    let user = {
        let user_path = profile_dir.join("user.json");
        let content = fs::read_to_string(&user_path)
            .with_context(|| format!("failed to read `{}`", user_path.display()))?;
        let user: User = serde_json::from_str(&content)
            .with_context(|| format!("failed to parse `{}`", user_path.display()))?;

        user
    };

    fs::create_dir_all(out_dir)
        .with_context(|| format!("failed to create `{}`", out_dir.display()))?;

    render_cards(out_dir, &user, &config)
}

pub fn generate_files(path: &Path) -> Result<()> {
    let mut svgs: Vec<String> = fs::read_dir(path)
        .with_context(|| format!("failed to read `{}`", path.display()))?
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.ends_with(".svg").then_some(name)
        })
        .collect();
    svgs.sort();

    svgs.sort_by_key(|n| match n.as_str() {
        "user.svg" => 0,
        "languages.svg" => 1,
        _ => 2,
    });

    let mut index_body = String::new();
    let mut chunks = svgs.chunks(2).peekable();
    while chunks.peek().is_some() {
        index_body.push_str(r#"<div class="row">"#);
        for name in chunks.next().unwrap() {
            index_body.push_str(&format!(
                r#"<div class="card">{}</div>"#,
                embed_svg(path, name)?,
            ));
        }
        index_body.push_str("</div>");
    }

    fs::write(path.join("index.html"), build_index_html(&index_body))
        .context("failed to write `index.html`")?;

    for name in &svgs {
        let html_name = name.replace(".svg", ".html");
        fs::write(path.join(&html_name), build_card_html(path, name)?)
            .with_context(|| format!("failed to write {}", html_name))?;
    }

    Ok(())
}

fn build_card_html(path: &Path, name: &str) -> Result<String> {
    let css = r#"body {
  margin: 0;
  padding: 20px;
}
[data-theme="dark"]  body {
  background: #0d1117;
  color: #e6edf3;
}
[data-theme="light"] body {
  background: #ffffff;
  color: #1f2328;
}
svg {
  max-width: 900px;
  width: 100%;
}"#;

    Ok(build_html(name, css, &embed_svg(path, name)?))
}

fn build_index_html(body: &str) -> String {
    let css = r#"body {
  font-family: sans-serif;
  max-width: 940px;
  margin: 0 auto;
  padding: 20px;
}
[data-theme="dark"]  body {
  background: #0d1117;
  color: #e6edf3;
}
[data-theme="light"] body {
  background: #ffffff;
  color: #1f2328;
}
.row {
  display: flex;
  gap: 16px;
  margin-bottom: 16px;
}
.card {
  flex: 1;
}
.card svg {
  width: 100%;
}"#;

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
  [data-theme="light"] .dark  {
    display: none;
  }
  [data-theme="light"] .light {
    display: inline;
  }
  [data-theme="dark"] .light {
    display: none;
  }
  [data-theme="dark"] .dark  {
    display: inline;
  }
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

    let theme_toggle = r#"<button
  id="theme-toggle"
  onclick="var next = document.documentElement.dataset.theme === 'light' ? 'dark' : 'light';
    document.documentElement.dataset.theme = next;
    localStorage.setItem('theme', next);
    this.textContent = next === 'light' ? '🌙 Dark' : '☀️ Light';
  ">
  </button>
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

fn embed_svg(path: &Path, name: &str) -> Result<String> {
    fs::read_to_string(path.join(name)).with_context(|| format!("failed to read `{}`", name))
}
