//! Only style terminal views. JSON, Markdown and single paths bypass these helpers.
use clap::builder::styling::{AnsiColor, Style, Styles};
use std::{
    env,
    fmt::Display,
    io::{self, IsTerminal},
    sync::LazyLock,
};

const ACCENT: Style = AnsiColor::Blue.on_default().bold();
const STRONG: Style = Style::new().bold();
const MUTED: Style = Style::new().dimmed();

pub(super) const HELP: Styles = Styles::styled()
    .header(ACCENT)
    .usage(ACCENT)
    .literal(STRONG)
    .placeholder(AnsiColor::Blue.on_default());

static COLOUR: LazyLock<bool> = LazyLock::new(|| {
    io::stdout().is_terminal()
        && env::var_os("NO_COLOR").is_none_or(|s| s.is_empty())
        && env::var_os("TERM").is_none_or(|s| s != "dumb")
        && env::var_os("CLICOLOR").is_none_or(|s| s != "0")
});

fn paint(style: Style, value: impl Display) -> String {
    if *COLOUR {
        format!("{style}{value}{style:#}")
    } else {
        value.to_string()
    }
}

pub(super) fn accent(value: impl Display) -> String {
    paint(ACCENT, value)
}
pub(super) fn strong(value: impl Display) -> String {
    paint(STRONG, value)
}
pub(super) fn muted(value: impl Display) -> String {
    paint(MUTED, value)
}
