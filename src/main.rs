use clap::Parser;

mod cli;

use cli::Cli;

fn main() {
    let cli = Cli::parse();

    let mut s = format!("Fetching data for \"{}\"", cli.username);
    if let Some(ref token) = cli.token {
        s.push_str(" using token \"");
        s.push_str(token);
        s.push_str("\".");
    }

    println!("{s}");
}
