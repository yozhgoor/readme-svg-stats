# readme-svg-stats

[![actions status][actions-badge]][actions-url]
[![crate version][crates-version-badge]][crates-url]
[![dependencies status][deps-badge]][deps-url]
![licenses][licenses-badge]

**Generate SVG stats cards for your GitHub profile**

`readme-svg-stats` generates SVG cards for your GitHub profile README, including a user stats card,
a language breakdown card, and per-repository cards. The cards are theme-aware (light/dark) and
configurable through a simple TOML file.

## Installation

With `cargo`:
```
cargo install readme-svg-stats
```

## Usage

```
readme-svg-stats
```

`readme-svg-stats` requires a GitHub personal access token to call the GraphQL API, you can provide
it using the `GITHUB_API_TOKEN` environment variable or the `--token` flag.

To create a token, access GitHub's settings and go to Developer Settings > Personal access token.

A classic PAT with `read:user` (plus `read:org` for the organization count) is enough. To include
private repositories, add `repo`.

For fine-grained tokens, grant read access to `User` and `Public repositories` (plus `Organization
membership` for the organization count). To include private repositories, add `Private
repositories`.

### Output directory

The default output directory is `cards` in the current directory. If you want to use a custom
directory, you can use the `--out-dir` flag:
```
readme-svg-stats --out-dir <path_to_output_dir>
```

To embed the card in your profile README:
```markdown
![User stats](cards/user.svg)
```

## Examples

<div align="center">
  <img src="examples/user.svg">
</div>
<div align="center">
  <img src="examples/languages.svg">
</div>
<div align="center">
  <img src="examples/aurora.svg">
  <img src="examples/coffee-notes.svg">
</div>

## Configuration

`readme-svg-stats` uses built-in defaults to generate the cards. You can use the `--config` flag if
you want to provide a path to a configuration file to control how the cards are generated.
```
readme-svg-stats --config <path_to_config>
```

You can use the configuration file to disable entire sections, hide specific stats, and limit
repository cards to a curated list.

Example of configuration:
```toml
[user]
enabled = true
show_stars = true
show_contributed_to = true
show_issues = true
show_commits = true
show_prs = true
show_organizations = true

[languages]
enabled = true
exclude = ["HTML", "CSS"]

[repos]
include = ["my-project", "todo-list-project"]
show_description = true
show_language = true
show_stars = true
show_forks = true
show_prs = true
show_issues = true
```

This is a personal project, heavily inspired by [github-readme-stats][gh-readme-stats]

[actions-badge]: https://github.com/yozhgoor/readme-svg-stats/actions/workflows/rust.yml/badge.svg
[actions-url]: https://github.com/yozhgoor/readme-svg-stats/actions
[crates-version-badge]: https://img.shields.io/crates/v/readme-svg-stats
[crates-url]: https://crates.io/crates/readme-svg-stats
[deps-badge]: https://deps.rs/repo/github/yozhgoor/readme-svg-stats/status.svg
[deps-url]: https://deps.rs/crate/readme-svg-stats
[licenses-badge]: https://img.shields.io/crates/l/readme-svg-stats
[gh-readme-stats]: https://github.com/anuraghazra/github-readme-stats
