//! `xr-php`: checks the recipes and shows what they make.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use time::OffsetDateTime;
use xr_php::index::{self, Channel, Index, Reader};
use xr_php::index_build::{self, Making};
use xr_php::recipe::{System, Version};
use xr_php::source::{self, Checked, Origin};
use xr_php::{Catalogue, Problem, containerfile, library, outside, packages, plan, rules, spec};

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
    /// Says what to build, as a matrix of GitHub Actions.
    Plan {
        /// The recipes as they were: only what changed since then is built.
        /// Without them, everything is.
        #[arg(long)]
        since: Option<PathBuf>,
    },
    /// Writes the file that makes the build image of a system.
    Containerfile {
        /// The system, `almalinux-10`.
        system: String,
    },
    /// Writes the file `rpmbuild` reads to make the packages.
    Spec {
        /// The PHP line, `8.4`.
        php: String,
        /// The system, `almalinux-10`.
        system: String,
    },
    /// Lists our libraries, in the order to compile them in.
    Libraries {
        /// Only the ones this PHP line uses, `8.4`.
        php: Option<String>,
    },
    /// Writes the file `rpmbuild` reads to make the package of a library.
    LibrarySpec {
        /// The library, `libsodium`.
        library: String,
        /// The system, `almalinux-10`.
        system: String,
    },
    /// Lists the extensions of a PHP line that do not come with PHP, in the order
    /// to compile them in, each one with the ones it is compiled with.
    Outside {
        /// The PHP line, `8.4`.
        php: String,
    },
    /// Writes the file `rpmbuild` reads to make the package of one of them.
    OutsideSpec {
        /// The extension, `redis`.
        extension: String,
        /// The PHP line, `8.4`.
        php: String,
        /// The system, `almalinux-10`.
        system: String,
    },
    /// Lists what is inside the extension packages, for the tests.
    Contents {
        /// The PHP line, `8.4`.
        php: String,
    },
    /// Brings the source of a PHP line and of its extensions, or of all our
    /// libraries, and checks it.
    Source {
        /// The PHP line, `8.4`. Without it, the libraries.
        php: Option<String>,
        /// The directory to put it in.
        #[arg(long)]
        into: PathBuf,
        /// A directory that already has the files, instead of the network.
        #[arg(long)]
        from: Option<PathBuf>,
    },
    /// Writes the index of a channel, and lists the files to publish with it.
    Index {
        /// The channel, `testing` or `stable`.
        #[arg(long, value_parser = channel)]
        channel: Channel,
        /// The directory with the packages that were made.
        #[arg(long)]
        packages: PathBuf,
        /// An index of this channel that was published before. Can be given many
        /// times: what is in any of them is not published again.
        #[arg(long)]
        published: Vec<PathBuf>,
        /// Only this system, for a rehearsal. Can be given many times.
        #[arg(long)]
        system: Vec<String>,
        /// The file to write.
        #[arg(long)]
        into: PathBuf,
    },
    /// Says if an index is good, as who downloads it has to.
    CheckIndex {
        /// The index.
        index: PathBuf,
        /// The channel it has to be of.
        #[arg(long, value_parser = channel)]
        channel: Channel,
        /// The last index that was accepted.
        #[arg(long)]
        last: Option<PathBuf>,
        /// Files to check against it. Can be given many times.
        #[arg(long)]
        file: Vec<PathBuf>,
    },
    /// Lists what is in an index, one line for each package.
    ShowIndex {
        /// The index.
        index: PathBuf,
    },
}

fn channel(name: &str) -> Result<Channel, String> {
    Channel::named(name).ok_or_else(|| "it is testing or stable".to_owned())
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    // Who only reads an index has no recipes.
    if let Some(result) = read_index(&arguments.command) {
        return answer(result);
    }
    let catalogue = match load(&arguments.recipes) {
        Ok(catalogue) => catalogue,
        Err(problems) => {
            for problem in &problems {
                eprintln!("{problem}");
            }
            eprintln!("recipes: FAILED, {} to fix", problems.len());
            return ExitCode::FAILURE;
        }
    };
    answer(run(&arguments.command, &catalogue))
}

fn answer(result: Result<String, String>) -> ExitCode {
    match result {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("xr-php: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: &Command, catalogue: &Catalogue) -> Result<String, String> {
    match command {
        Command::Check => Ok(summary(catalogue)),
        Command::List => Ok(list(catalogue)),
        Command::Plan { since } => {
            let before = since
                .as_deref()
                .and_then(|directory| Catalogue::read(directory).ok());
            if since.is_some() && before.is_none() {
                // They were written for another version of this tool.
                eprintln!("the recipes of before cannot be read: everything is built");
            }
            Ok(format!(
                "{}\n",
                plan::matrix(&plan::plan(catalogue, before.as_ref()))
            ))
        }
        Command::Containerfile { system } => {
            let system = find_system(catalogue, system)?;
            containerfile::containerfile(catalogue, system)
                .ok_or_else(|| format!("nothing knows how to prepare {}", system.family))
        }
        Command::Spec { php, system } => Ok(spec::spec(
            catalogue,
            find_version(catalogue, php)?,
            find_system(catalogue, system)?,
        )),
        Command::Libraries { php } => {
            let libraries = match php {
                Some(php) => catalogue.libraries_of(&find_version(catalogue, php)?.line),
                None => catalogue.all_libraries(),
            };
            let lines: Vec<String> = libraries
                .iter()
                .map(|library| format!("{}\n", library.name))
                .collect();
            Ok(lines.concat())
        }
        Command::LibrarySpec { library, system } => {
            let library = catalogue
                .libraries
                .get(library)
                .ok_or_else(|| format!("no recipe for the library {library}"))?;
            Ok(library::spec(
                library,
                &catalogue.with_needs(&library.needs),
                find_system(catalogue, system)?,
            ))
        }
        Command::Outside { php } => {
            let version = find_version(catalogue, php)?;
            let lines: Vec<String> = outside::order(catalogue, &version.line)
                .into_iter()
                .map(|(extension, uses)| {
                    let line = format!("{} {}", extension.name, uses.join(" "));
                    format!("{}\n", line.trim_end())
                })
                .collect();
            Ok(lines.concat())
        }
        Command::OutsideSpec {
            extension,
            php,
            system,
        } => {
            let version = find_version(catalogue, php)?;
            let found = catalogue
                .extensions_of(&version.line)
                .filter_map(|known| Some((known, known.outside.as_ref()?)))
                .find(|(known, _)| known.name == *extension);
            let (known, from) = found.ok_or_else(|| {
                format!("PHP {php} has no extension {extension} that comes from outside")
            })?;
            let system = find_system(catalogue, system)?;
            Ok(outside::spec(catalogue, known, from, version, system))
        }
        Command::Contents { php } => Ok(spec::contents(catalogue, find_version(catalogue, php)?)),
        Command::Source { php, into, from } => {
            let origin = from.clone().map_or(Origin::Network, Origin::Directory);
            let checked = match php {
                Some(php) => {
                    let version = find_version(catalogue, php)?;
                    let mut checked = vec![source::php(version, &origin, into)?];
                    checked.extend(source::extensions(catalogue, &version.line, &origin, into)?);
                    checked
                }
                None => source::libraries(catalogue, &origin, into)?,
            };
            Ok(sources(&checked))
        }
        Command::Index {
            channel,
            packages,
            published,
            system,
            into,
        } => make_index(catalogue, *channel, packages, published, system, into),
        Command::CheckIndex { .. } | Command::ShowIndex { .. } => {
            unreachable!("an index is read before the recipes")
        }
    }
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|error| format!("{}: {error}", path.display()))
}

/// The commands that have nothing to do with the recipes.
fn read_index(command: &Command) -> Option<Result<String, String>> {
    match command {
        Command::CheckIndex {
            index,
            channel,
            last,
            file,
        } => Some(check_index(index, *channel, last.as_deref(), file)),
        Command::ShowIndex { index } => Some(read(index).and_then(|text| {
            let index = Index::parse(&text).map_err(|why| why.to_string())?;
            Ok(show(&index))
        })),
        _ => None,
    }
}

fn check_index(
    path: &Path,
    channel: Channel,
    last: Option<&Path>,
    files: &[PathBuf],
) -> Result<String, String> {
    let text = read(path)?;
    let last = last.map(read).transpose()?;
    let reader = Reader {
        channel,
        last: last.as_deref(),
        now: OffsetDateTime::now_utc(),
    };
    let refused = |why: index::Refusal| format!("{}: refused: {why}", path.display());
    let index = Index::accept(&text, reader).map_err(refused)?;
    for file in files {
        index.check_file(file).map_err(refused)?;
    }
    Ok(format!(
        "index: ok ({channel}, number {}, {} packages, good until {}, {} files checked)\n",
        index.number,
        index.packages.len(),
        index.expires,
        files.len()
    ))
}

fn make_index(
    catalogue: &Catalogue,
    channel: Channel,
    files: &Path,
    published: &[PathBuf],
    systems: &[String],
    into: &Path,
) -> Result<String, String> {
    let systems: Vec<&System> = if systems.is_empty() {
        catalogue.systems.values().collect()
    } else {
        systems
            .iter()
            .map(|id| find_system(catalogue, id))
            .collect::<Result<_, _>>()?
    };
    let published: Vec<Index> = published
        .iter()
        .map(|path| Index::parse(&read(path)?).map_err(|why| format!("{}: {why}", path.display())))
        .collect::<Result<_, String>>()?;
    let made = index_build::make(Making {
        catalogue,
        systems: &systems,
        channel,
        files,
        published: &published,
        now: OffsetDateTime::now_utc(),
    })
    .map_err(|problems| format!("no index was made:\n  {}", problems.join("\n  ")))?;
    fs::write(into, made.index.text()).map_err(|error| format!("{}: {error}", into.display()))?;
    let lines: Vec<String> = made
        .new
        .iter()
        .map(|path| format!("{}\n", path.display()))
        .collect();
    Ok(lines.concat())
}

/// What the tests of the packages compare with the packages themselves.
fn show(index: &Index) -> String {
    let mut text = String::new();
    for entry in &index.packages {
        // Writing to a String never fails.
        let _ = writeln!(
            text,
            "{}|{}|{}|{}|{}|{}|{}|{}",
            entry.file,
            entry.name,
            entry.version,
            entry.release,
            entry.arch,
            entry.size,
            entry.license,
            entry.needs.join(" ")
        );
    }
    text
}

fn find_version<'a>(catalogue: &'a Catalogue, php: &str) -> Result<&'a Version, String> {
    catalogue
        .versions
        .get(php)
        .ok_or_else(|| format!("there is no recipe for PHP {php}"))
}

fn find_system<'a>(catalogue: &'a Catalogue, id: &str) -> Result<&'a System, String> {
    catalogue
        .systems
        .get(id)
        .ok_or_else(|| format!("there is no recipe for the system {id}"))
}

fn sources(checked: &[Checked]) -> String {
    let mut text = String::new();
    for file in checked {
        // Writing to a String never fails.
        let _ = write!(text, "{}  {}", file.sha256, file.path.display());
        if let Some(signer) = &file.signed_by {
            let _ = write!(text, "  signed by {signer}");
        }
        text.push('\n');
    }
    text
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
        "recipes: ok ({} PHP, {} extensions, {} libraries, {} systems)\n",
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
                let mark = match (package.development, package.default) {
                    (true, _) => '!',
                    (false, true) => '*',
                    (false, false) => ' ',
                };
                let needs = if package.needs.is_empty() {
                    String::new()
                } else {
                    format!("needs {}", package.needs.join(", "))
                };
                let line = format!(
                    "  {mark} {:<25} {:<16} {needs}",
                    package.name, package.version
                );
                text.push_str(line.trim_end());
                text.push('\n');
            }
            if !version.waiting.is_empty() {
                let waiting = version.waiting.join(", ");
                let _ = writeln!(text, "  without a stable version for it: {waiting}");
            }
            text.push('\n');
        }
    }
    text.push_str("* installed unless someone says otherwise\n");
    text.push_str("! for who is writing a site, and not for a server with sites\n");
    text
}
