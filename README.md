# readme-svg-stats

[![actions status][actions-badge]][actions-url]
[![crate version][crates-version-badge]][crates-url]
[![dependencies status][deps-badge]][deps-url]
![licenses][licenses-badge]

**Generate SVG stats cards for your GitHub profile**

`readme-svg-stats` generate SVG cards for your GitHub profile README, including a user stats card, a
language breakdown card and per-repository cards. The cards are theming aware (light/dark) and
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

A GitHub token is required since this program is using the GitHub GraphQL API to fetch the data
needed to generate the cards.

You can pass that token using the `GITHUB_TOKEN` environment variable or as argument:
```
readme-svg-stats <token>
```

To embed the card in your profile README:
```markdown
![User stats](cards/user.svg)
```

## Examples

![User stats](examples/user.svg)
![Languages](examples/languages.svg)
![Aurora](examples/aurora.svg)
![Coffee Notes](examples/coffee-notes.svg)

## Configuration

`readme-svg-stats` can read an optional `readme_stats.toml` file to control which cards are
generated and which fields appear. You can disable entire sections, hide specific stats and limits
repo cards to a curated lists.

Example of `readme_stats.toml`:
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

[actions-badge]: https://github.com/yozhgoor/readme-svg-stats/actions/workflows/rust.yml/badge.svg
[actions-url]: https://github.com/yozhgoor/readme-svg-stats/actions
[crates-version-badge]: https://img.shields.io/crates/v/readme-svg-stats
[crates-url]: https://crates.io/crates/readme-svg-stats
[deps-badge]: https://deps.rs/repo/github/yozhgoor/readme-svg-stats/status.svg
[deps-url]: https://deps.rs/crate/readme-svg-stats
[licenses-badge]: https://img.shields.io/crates/l/readme-svg-stats
