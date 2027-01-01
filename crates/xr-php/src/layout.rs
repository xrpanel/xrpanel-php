//! Where everything is installed, and what the packages are called. The panel
//! depends on these names and paths: they do not change.

/// The directory of all PHP versions.
pub const ROOT: &str = "/opt/xrpanel/php";

/// The directory of the libraries we build, for all PHP versions. Only our
/// own files look there: the system does not know it.
pub const LIBRARIES: &str = "/opt/xrpanel/php/lib";

/// The directory of their headers.
pub const HEADERS: &str = "/opt/xrpanel/php/include";

/// The paths and names of one PHP line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    digits: String,
}

impl Layout {
    /// The layout of a line, `8.4`.
    #[must_use]
    pub fn new(line: &str) -> Self {
        Self {
            digits: line.replace('.', ""),
        }
    }

    /// `/opt/xrpanel/php/84`.
    #[must_use]
    pub fn prefix(&self) -> String {
        format!("{ROOT}/{}", self.digits)
    }

    /// The FPM.
    #[must_use]
    pub fn fpm(&self) -> String {
        format!("{}/sbin/php-fpm", self.prefix())
    }

    /// The command line.
    #[must_use]
    pub fn cli(&self) -> String {
        format!("{}/bin/php", self.prefix())
    }

    /// The `php.ini`.
    #[must_use]
    pub fn ini(&self) -> String {
        format!("{}/etc/php.ini", self.prefix())
    }

    /// The directory of one `.ini` per module.
    #[must_use]
    pub fn ini_directory(&self) -> String {
        format!("{}/etc/php.d", self.prefix())
    }

    /// The directory of the modules.
    #[must_use]
    pub fn modules(&self) -> String {
        format!("{}/lib/modules", self.prefix())
    }

    /// The options of `configure` that put everything in its place.
    #[must_use]
    pub fn options(&self, libdir: &str) -> Vec<String> {
        let prefix = self.prefix();
        vec![
            format!("--prefix={prefix}"),
            format!("--sysconfdir={prefix}/etc"),
            // Given only as share, some lines add the php by themselves and
            // others do not.
            format!("--datadir={prefix}/share/php"),
            format!("--mandir={prefix}/share/man"),
            "--localstatedir=/var".to_owned(),
            format!("--with-libdir={libdir}"),
            format!("--with-config-file-path={prefix}/etc"),
            format!("--with-config-file-scan-dir={}", self.ini_directory()),
        ]
    }

    /// `xr-php84`: the FPM, the command line and the base.
    #[must_use]
    pub fn base_package(&self) -> String {
        format!("xr-php{}", self.digits)
    }

    /// `xr-php84-devel`: to compile extensions.
    #[must_use]
    pub fn devel_package(&self) -> String {
        self.extension_package("devel")
    }

    /// `xr-php84-gd`.
    #[must_use]
    pub fn extension_package(&self, extension: &str) -> String {
        format!("{}-{extension}", self.base_package())
    }
}

/// `xr-lib-libsodium`: a library we build.
#[must_use]
pub fn library_package(library: &str) -> String {
    format!("xr-lib-{library}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The names and paths the panel expects.
    #[test]
    fn the_layout_is_the_one_the_panel_expects() {
        let layout = Layout::new("8.4");
        assert_eq!(layout.prefix(), "/opt/xrpanel/php/84");
        assert_eq!(layout.fpm(), "/opt/xrpanel/php/84/sbin/php-fpm");
        assert_eq!(layout.cli(), "/opt/xrpanel/php/84/bin/php");
        assert_eq!(layout.ini(), "/opt/xrpanel/php/84/etc/php.ini");
        assert_eq!(layout.ini_directory(), "/opt/xrpanel/php/84/etc/php.d");
        assert_eq!(layout.modules(), "/opt/xrpanel/php/84/lib/modules");
        assert_eq!(layout.base_package(), "xr-php84");
        assert_eq!(layout.devel_package(), "xr-php84-devel");
        assert_eq!(layout.extension_package("gd"), "xr-php84-gd");
        assert_eq!(library_package("libsodium"), "xr-lib-libsodium");
    }
}
