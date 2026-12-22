//! `xr-php`: checks the recipes and shows what they make.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use xr_php::{Catalogue, Problem, packages, rules};

/// The recipes of the PHP packages.
#[derive(Debug, Parser)]
#[command(name = "xr-php", version)]
struct Arguments {
    /// The directory of the recipes.
    #[arg(long, global = true, default_value = "recipes")]
    recipes: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Checks every recipe, and says everything that is wrong.
    Check,
    /// Lists the packages the recipes make.
    List,
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    match load(&arguments.recipes) {
        Ok(catalogue) => {
            match arguments.command {
                Command::Check => println!("{}", summary(&catalogue)),
                Command::List => print!("{}", list(&catalogue)),
            }
            ExitCode::SUCCESS
        }
        Err(problems) => {
            for problem in &problems {
                eprintln!("{problem}");
            }
            eprintln!("recipes: FAILED, {} to fix", problems.len());
            ExitCode::FAILURE
        }
    }
}

/// Only good recipes come out of here: a list of packages made from bad ones
/// would be worth nothing.
fn load(directory: &Path) -> Result<Catalogue, Vec<Problem>> {
    let catalogue = Catalogue::read(directory)?;
    let problems = rules::check(&catalogue);
    if problems.is_empty() {
        Ok(catalogue)
    } else {
        Err(problems)
    }
}

fn summary(catalogue: &Catalogue) -> String {
    format!(
        "recipes: ok ({} PHP, {} extensions, {} libraries, {} systems)",
        catalogue.versions.len(),
        catalogue.extensions.len(),
        catalogue.libraries.len(),
        catalogue.systems.len(),
    )
}

fn list(catalogue: &Catalogue) -> String {
    let mut text = String::new();
    for system in catalogue.systems.values() {
        for version in catalogue.versions.values() {
            // Writing to a String never fails.
            let _ = writeln!(text, "PHP {} on {}", version.version, system.id);
            for package in packages::packages(catalogue, version, system) {
                let mark = if package.default { '*' } else { ' ' };
                let needs = if package.needs.is_empty() {
                    String::new()
                } else {
                    format!("needs {}", package.needs.join(", "))
                };
                let line = format!(
                    "  {mark} {:<20} {:<16} {needs}",
                    package.name, package.version
                );
                text.push_str(line.trim_end());
                text.push('\n');
            }
            text.push('\n');
        }
    }
    text.push_str("* installed unless someone says otherwise\n");
    text
}
