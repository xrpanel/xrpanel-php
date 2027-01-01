//! The libraries the system does not have: one spec for each.
//!
//! A library is a package of its own, and all PHP versions share it. A fix in
//! one is a new package of that library and of nothing else: what uses it asks
//! for the name the library has inside, `libsodium.so.26`, and for a version
//! that is not older than the one it was compiled with.

use crate::layout::{HEADERS, LIBRARIES, ROOT, library_package};
use crate::recipe::{Library, System, Tool};
use crate::spec::{compiler_options, fill};

const LIBRARY: &str = include_str!("spec/library.spec.in");
const PUT_POLICY: &str = include_str!("spec/policy.sh.in");

/// What an extension or another library writes to ask for this one.
#[must_use]
pub fn requires(library: &Library) -> String {
    library
        .sonames
        .iter()
        .map(|soname| {
            format!(
                "Requires: {} >= {}\n",
                offer(library, soname),
                library.package_version()
            )
        })
        .collect::<Vec<_>>()
        .concat()
}

/// The name under which a library is offered to our own packages. It has our
/// prefix: nothing else in the system asks for it.
fn offer(library: &Library, soname: &str) -> String {
    format!("{}({soname})", library_package(&library.name))
}

/// `rpmbuild` reads each file and asks for the libraries it uses by their
/// names in the system. For ours nobody answers, so they are left out: this is
/// what comes after `^` in the expression.
#[must_use]
pub fn not_asked(libraries: &[&Library]) -> String {
    let names: Vec<String> = libraries
        .iter()
        .flat_map(|library| &library.sonames)
        .map(|soname| format!("{}[(]", soname.replace('.', "[.]")))
        .collect();
    [vec![format!("{ROOT}/")], names].concat().join("|")
}

/// The commands that keep the licenses that are only in the recipe.
#[must_use]
pub fn notices(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let text = text.trim();
    format!("cat > xr-licenses/NOTICES << 'XR_NOTICES'\n{text}\nXR_NOTICES\n")
}

/// The commands that put our policy inside `ImageMagick`. Its source has an
/// empty one there, and the build stops if it is not where it was.
fn policy(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let text = text.trim();
    format!("cat > xr-policy.xml << 'XR_POLICY'\n{text}\nXR_POLICY\n{PUT_POLICY}")
}

/// The spec of a library on a system. `needs` are the ones it uses.
#[must_use]
pub fn spec(library: &Library, needs: &[&Library], system: &System) -> String {
    let options: Vec<String> = library
        .configure
        .iter()
        .map(|option| format!(" \\\n    {option}"))
        .collect();
    let options = options.concat();
    // It finds the others by itself, and not through the system. The others may
    // be of the same package.
    let alone = needs.is_empty() && library.sonames.len() == 1;
    let rpath = if alone { "" } else { LIBRARIES };
    let (compile, install, check) = match library.tool {
        Tool::Autotools => (
            format!(
                "./configure \\\n    --prefix={ROOT} \\\n    --libdir={LIBRARIES}{options}\n\
                 make %{{?_smp_mflags}}"
            ),
            "make install DESTDIR=%{buildroot}",
            if library.tests {
                "make check %{?_smp_mflags}"
            } else {
                ""
            },
        ),
        Tool::Cmake => (
            format!(
                "cmake -S . -B xr-build \\\n    -DCMAKE_BUILD_TYPE=Release \\\n    \
                 -DCMAKE_INSTALL_PREFIX={ROOT} \\\n    -DCMAKE_INSTALL_LIBDIR=lib \\\n    \
                 -DCMAKE_INSTALL_RPATH={rpath}{options}\n\
                 cmake --build xr-build %{{?_smp_mflags}}"
            ),
            "DESTDIR=%{buildroot} cmake --install xr-build",
            "",
        ),
    };
    let directory = library
        .directory
        .clone()
        .unwrap_or_else(|| format!("{}-{}", library.name, library.version));
    let requires: Vec<String> = needs.iter().map(|need| requires(need)).collect();
    let devel_requires: Vec<String> = needs
        .iter()
        .map(|need| format!("Requires: {}-devel\n", library_package(&need.name)))
        .collect();
    // Its own name too: rpm asks for it because of the link in the headers.
    let ours: Vec<&Library> = needs.iter().copied().chain([library]).collect();
    let provides: Vec<String> = library
        .sonames
        .iter()
        .map(|soname| format!("Provides: {} = %{{version}}\n", offer(library, soname)))
        .collect();
    fill(
        LIBRARY,
        &[
            ("package", &library_package(&library.name)),
            ("name", &library.name),
            ("version", &library.package_version()),
            ("directory", &directory),
            ("policy", &policy(&library.policy)),
            ("release", &format!("{}.{}", library.release, system.tag)),
            ("summary", &library.summary),
            ("license", &library.license),
            ("license_files", &library.license_files.join(" ")),
            ("licenses", &notices(&library.notices)),
            ("source", &library.source),
            ("advisories", &library.advisories),
            ("provides", &provides.concat()),
            ("requires", &requires.concat()),
            ("not_asked", &not_asked(&ours)),
            ("devel_requires", &devel_requires.concat()),
            ("cflags", &compiler_options(system)),
            ("compile", &compile),
            ("install", install),
            ("check", check),
            ("sonames", &library.sonames.join(" ")),
            ("rpath", rpath),
            ("root", ROOT),
            ("libraries", LIBRARIES),
            ("headers", HEADERS),
        ],
    )
}
