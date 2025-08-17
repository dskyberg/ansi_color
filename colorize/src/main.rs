use ansi_color::prelude::*;
use clap::{Arg, ArgAction, command};
use std::env;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let matches = command!() // requires `cargo` feature
        .arg(
            Arg::new("fg")
                .short('f')
                .long("fg")
                .help("Foreground color"),
        )
        .arg(
            Arg::new("bg")
                .short('b')
                .long("bg")
                .help("Background color"),
        )
        .arg(
            Arg::new("attr")
                .short('a')
                .long("attr")
                .num_args(0..5)
                .value_delimiter(',')
                .value_name("ATTR")
                .value_parser(clap::builder::PossibleValuesParser::new([
                    "bold",
                    "italic",
                    "underline",
                    "strikethrough",
                    "inverse",
                ]))
                .help("Display attributes"),
        )
        .arg(
            Arg::new("4bit")
                .short('4')
                .action(ArgAction::SetTrue)
                .help("Just use 4-bit colors"),
        )
        .arg(
            Arg::new("newline")
                .short('n')
                .action(ArgAction::SetTrue)
                .help("Add a newline after printing the text"),
        )
        .arg(
            Arg::new("reset")
                .short('r')
                .action(ArgAction::SetTrue)
                .help("Reset the terminal after printing the text"),
        )
        .arg(
            Arg::new("text")
                .trailing_var_arg(true)
                .allow_hyphen_values(true)
                .num_args(0..)
                .help(
                    "Text to display.  If no text is provided, the program will read from stdin.",
                ),
        )
        .arg(
            Arg::new("dry_run")
                .short('d')
                .action(ArgAction::SetTrue)
                .help("Dry run"),
        )
        .get_matches();

    // Check the COLORTERM env var.  If it's "truecolor" or "24bit", we'll use that.
    let true_color = if let Ok(color_term) = env::var("COLORTERM") {
        ["truecolor", "24bit"].iter().any(|s| s == &color_term)
    } else {
        false
    };

    let mut cs = if matches.get_flag("4bit") || !true_color {
        ColorString::new().use_4bit()
    } else {
        ColorString::new()
    };

    if let Some(fg) = matches.get_one::<String>("fg") {
        cs.add_fg(Color::from(fg.as_str()));
    }
    if let Some(bg) = matches.get_one::<String>("bg") {
        cs.add_bg(Color::from(bg.as_str()));
    }
    if let Some(attrs) = matches.get_many::<String>("attr") {
        cs.add_attrs(attrs.map(|s| Attribute::from(s.as_str())).collect());
    }

    cs.add_reset(matches.get_flag("reset"));
    cs.add_newline(matches.get_flag("newline"));

    if matches.get_flag("dry_run") {
        println!("{cs:#?}");
        return Ok(());
    }

    print!("{cs}");

    if let Some(text) = matches.get_many::<String>("text") {
        for text in text {
            print!("{text}");
        }
    } else {
        let mut input = String::new();
        while io::stdin().read_line(&mut input)? > 0 {
            print!("{input}");
            let _ = io::stdout().flush();
        }
    }

    if matches.get_flag("reset") {
        print!("{}", reset());
    }
    if matches.get_flag("newline") {
        println!();
    }

    Ok(())
}
