//! The extensions whose author gives the module ready, and not its code.
//!
//! Such a module is taken as it is, to the last byte: its license says so, and
//! nothing we could do to it would make it ours. The package only puts it in its
//! place, with its license and the file that turns it on.

use crate::layout::Layout;
use crate::recipe::{Extension, Module, Outside, System, Version};
use crate::spec::{extension_ini, fill, join, module_files};

const PREBUILT: &str = include_str!("spec/prebuilt.spec.in");

/// The extensions that may come ready, and where their authors keep them: the
/// address before the version, and after it. No other may.
const FROM: [(&str, &str, &str); 1] = [(
    "ioncube",
    "https://downloads.ioncube.com/loader_downloads/ioncube_loaders_lin_x86-64_",
    ".tar.gz",
)];

/// The address of a version of an extension that may come ready.
#[must_use]
pub fn address(extension: &str, version: &str) -> Option<String> {
    FROM.iter()
        .find(|(name, ..)| *name == extension)
        .map(|(_, before, after)| format!("{before}{version}{after}"))
}

/// The spec of an extension that comes ready, for a PHP line on a system.
/// `module` is its file inside the source.
#[must_use]
pub fn spec(
    extension: &Extension,
    outside: &Outside,
    module: &str,
    version: &Version,
    system: &System,
) -> String {
    let layout = Layout::new(&version.line);
    let modules = &extension.modules;
    fill(
        PREBUILT,
        &[
            ("package", &layout.extension_package(&extension.name)),
            ("name", &extension.name),
            ("summary", &extension.summary),
            ("line", &version.line),
            ("version", &outside.version),
            ("release", &format!("{}.{}", outside.release, system.tag)),
            ("license", &outside.license),
            ("license_files", &outside.license_files.join(" ")),
            ("advisories", &outside.advisories),
            ("source", &outside.source),
            ("base", &layout.base_package()),
            ("api", &version.api),
            ("prefix", &layout.prefix()),
            ("ini_directory", &layout.ini_directory()),
            ("modules_directory", &layout.modules()),
            ("module", module),
            // The rules say it has one.
            ("so", &join(modules.iter().map(|one| one.name.as_str()), "")),
            (
                "ini",
                &join(
                    modules
                        .iter()
                        .map(|one| extension_ini(&layout, extension, one)),
                    "\n",
                ),
            ),
            ("modules", &join(modules.iter().map(Module::shown), " ")),
            ("files", &module_files(&layout, extension)),
        ],
    )
}
