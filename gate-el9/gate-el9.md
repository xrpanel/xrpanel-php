# Gate, AlmaLinux 9

Image: `almalinux@sha256:02df05719ef287ebd0df0a1eedb9172a00bd70703aed7b25660e426b8e0d6047`. Built on: `the same`. Commit: `2eae06f`. Runner: 4 processors, 16 GiB.

| Stage | Result | Time |
| --- | --- | --- |
| Build and pack | ok | 409 s |
| Clean install, rpmbuild | ok | 56 s |
| Clean install, nFPM | ok | 37 s |
| Reload under load | ok | 48 s |
| Next to Remi | ok | 66 s |
| Libraries | ok | 39 s |
| SELinux labels | ok | 23 s |
| Oldest processor | ok | 20 s |

## 1. Build time and size

PHP 8.4.29, AlmaLinux 9.9 (Chartreuse Bobcat), gcc (GCC) 11.5.0 20240719 (Red Hat 11.5.0-17), GNU ld version 2.35.2-72.el9.

| Phase | Time |
| --- | --- |
| Installing the build dependencies | 44 s |
| Downloading and checking the sources | 2 s |
| Compiling libsodium | 20 s |
| PHP: configure | 28 s |
| PHP: make (4 processors) | 270 s |
| Staging and stripping | 12 s |
| Packing with rpmbuild | 10 s |
| Packing with nFPM | 2 s |

Installed tree: 130.25 MiB with debug information, 54.67 MiB without.

Build dependencies not found in BaseOS, AppStream or CRB: libsodium-devel.

Modules that were not built: none.

Processor the programs ask for: unmarked.

PHP API: `20240924`. Signature of the PHP source:

```
[GNUPG:] GOODSIG 56A97AF7600A39A6 Calvin Buckley (PHP) <calvinb@php.net>
[GNUPG:] VALIDSIG 9D7F99A0CB8F05C8A6958D6256A97AF7600A39A6 2026-12-15 1797351908 0 4 0 22 10 00 9D7F99A0CB8F05C8A6958D6256A97AF7600A39A6
```

## 2. rpmbuild and nFPM

| Package | rpmbuild | nFPM | Only rpmbuild requires | Only nFPM requires | Same files, modes, owners and flags |
| --- | --- | --- | --- | --- | --- |
| xr-lib-libsodium | 0.20 MiB | 0.22 MiB | none | none | NO |
| xr-php84 | 5.50 MiB | 6.96 MiB | none | none | NO |
| xr-php84-bcmath | 0.03 MiB | 0.03 MiB | none | none | yes |
| xr-php84-devel | 0.79 MiB | 1.18 MiB | none | none | yes |
| xr-php84-gd | 0.12 MiB | 0.14 MiB | none | none | yes |
| xr-php84-intl | 0.17 MiB | 0.20 MiB | none | none | yes |
| xr-php84-mbstring | 0.50 MiB | 0.68 MiB | none | none | yes |
| xr-php84-mysqlnd | 0.13 MiB | 0.15 MiB | none | none | yes |
| xr-php84-opcache | 0.48 MiB | 0.55 MiB | none | none | yes |
| xr-php84-pdo | 0.08 MiB | 0.10 MiB | none | none | yes |
| xr-php84-soap | 0.14 MiB | 0.15 MiB | none | none | yes |
| xr-php84-sodium | 0.03 MiB | 0.04 MiB | none | none | yes |
| xr-php84-xml | 0.66 MiB | 0.86 MiB | none | none | yes |
| xr-php84-zip | 0.03 MiB | 0.04 MiB | none | none | yes |

Differences in the files (`<` rpmbuild, `>` nFPM):

```
xr-lib-libsodium:
< lrwxrwxrwx root:root  /opt/xrpanel/php/lib/libsodium.so
< lrwxrwxrwx root:root  /opt/xrpanel/php/lib/libsodium.so.26
> l--------- root:root  /opt/xrpanel/php/lib/libsodium.so
> l--------- root:root  /opt/xrpanel/php/lib/libsodium.so.26
xr-php84:
< lrwxrwxrwx root:root  /opt/xrpanel/php/84/bin/phar
> l--------- root:root  /opt/xrpanel/php/84/bin/phar
```

What the base package requires, as rpmbuild found it:

```
/opt/xrpanel/php/84/bin/php
libacl.so.1()(64bit)
libacl.so.1(ACL_1.0)(64bit)
libbz2.so.1()(64bit)
libc.so.6()(64bit)
libc.so.6(GLIBC_2.11)(64bit)
libc.so.6(GLIBC_2.14)(64bit)
libc.so.6(GLIBC_2.15)(64bit)
libc.so.6(GLIBC_2.17)(64bit)
libc.so.6(GLIBC_2.2.5)(64bit)
libc.so.6(GLIBC_2.25)(64bit)
libc.so.6(GLIBC_2.27)(64bit)
libc.so.6(GLIBC_2.29)(64bit)
libc.so.6(GLIBC_2.3)(64bit)
libc.so.6(GLIBC_2.3.2)(64bit)
libc.so.6(GLIBC_2.3.4)(64bit)
libc.so.6(GLIBC_2.30)(64bit)
libc.so.6(GLIBC_2.32)(64bit)
libc.so.6(GLIBC_2.33)(64bit)
libc.so.6(GLIBC_2.34)(64bit)
libc.so.6(GLIBC_2.4)(64bit)
libc.so.6(GLIBC_2.6)(64bit)
libc.so.6(GLIBC_2.7)(64bit)
libc.so.6(GLIBC_2.8)(64bit)
libcrypto.so.3()(64bit)
libcrypto.so.3(OPENSSL_3.0.0)(64bit)
libcrypto.so.3(OPENSSL_3.2.0)(64bit)
libcurl.so.4()(64bit)
libm.so.6()(64bit)
libm.so.6(GLIBC_2.2.5)(64bit)
libm.so.6(GLIBC_2.27)(64bit)
libm.so.6(GLIBC_2.29)(64bit)
libncurses.so.6()(64bit)
libreadline.so.8()(64bit)
libssl.so.3()(64bit)
libssl.so.3(OPENSSL_3.0.0)(64bit)
libstdc++.so.6()(64bit)
libtinfo.so.6()(64bit)
libxml2.so.2()(64bit)
libxml2.so.2(LIBXML2_2.4.30)(64bit)
libxml2.so.2(LIBXML2_2.5.2)(64bit)
libxml2.so.2(LIBXML2_2.6.0)(64bit)
libxml2.so.2(LIBXML2_2.6.11)(64bit)
libxml2.so.2(LIBXML2_2.6.8)(64bit)
libz.so.1()(64bit)
rtld(GNU_HASH)
```
### Clean install from `nfpm`

Packages the system had to add:

```
freetype graphite2 harfbuzz libX11 libX11-common libXau libXpm libbrotli libicu libjpeg-turbo libpng libwebp libxcb libxslt libzip oniguruma
```

| Check | Result |
| --- | --- |
| `php -v` | PHP 8.4.29 (cli) (built: Dec 22 2026 02:37:15) (NTS) |
| `php-fpm -v` | PHP 8.4.29 (fpm-fcgi) (built: Dec 22 2026 02:37:15) (NTS) |
| The command line loads every module without a warning | ok |
| The FPM loads every module without a warning | ok |
| `php-fpm -t --fpm-config` | ok |
| `pcntl` is missing from the FPM | ok |
| `ffi` is missing from the command line | ok |
| `enable_dl` is off | ok |
| Every shared library is found | ok |
| An extension cannot be installed without its PHP | ok |

Command line modules: bcmath bz2 calendar Core ctype curl date dom exif fileinfo filter ftp gd gettext hash iconv intl json libxml mbstring mysqli mysqlnd openssl pcntl pcre PDO pdo_mysql pdo_sqlite Phar posix random readline Reflection session shmop SimpleXML soap sockets sodium SPL sqlite3 standard sysvmsg sysvsem sysvshm tokenizer xml xmlreader xmlwriter xsl Zend OPcache zip zlib

FPM modules: bcmath bz2 calendar cgi-fcgi Core ctype curl date dom exif fileinfo filter ftp gd gettext hash iconv intl json libxml mbstring mysqli mysqlnd openssl pcre PDO pdo_mysql pdo_sqlite Phar posix random Reflection session shmop SimpleXML soap sockets sodium SPL sqlite3 standard sysvmsg sysvsem sysvshm tokenizer xml xmlreader xmlwriter xsl Zend OPcache zip zlib

Left in `/opt` after removing the packages: /opt/xrpanel /opt/xrpanel/php /opt/xrpanel/php/84 /opt/xrpanel/php/84/bin /opt/xrpanel/php/84/etc /opt/xrpanel/php/84/etc/php.d /opt/xrpanel/php/84/include /opt/xrpanel/php/84/include/php /opt/xrpanel/php/84/include/php/TSRM /opt/xrpanel/php/84/include/php/Zend /opt/xrpanel/php/84/include/php/Zend/Optimizer /opt/xrpanel/php/84/include/php/ext /opt/xrpanel/php/84/include/php/ext/curl /opt/xrpanel/php/84/include/php/ext/date /opt/xrpanel/php/84/include/php/ext/date/lib /opt/xrpanel/php/84/include/php/ext/dom /opt/xrpanel/php/84/include/php/ext/filter /opt/xrpanel/php/84/include/php/ext/gd /opt/xrpanel/php/84/include/php/ext/gd/libgd /opt/xrpanel/php/84/include/php/ext/hash /opt/xrpanel/php/84/include/php/ext/hash/xxhash /opt/xrpanel/php/84/include/php/ext/iconv /opt/xrpanel/php/84/include/php/ext/json /opt/xrpanel/php/84/include/php/ext/libxml /opt/xrpanel/php/84/include/php/ext/mbstring /opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl /opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl/mbfl /opt/xrpanel/php/84/include/php/ext/mysqli /opt/xrpanel/php/84/include/php/ext/mysqlnd /opt/xrpanel/php/84/include/php/ext/pcre /opt/xrpanel/php/84/include/php/ext/pcre/pcre2lib /opt/xrpanel/php/84/include/php/ext/pdo /opt/xrpanel/php/84/include/php/ext/phar /opt/xrpanel/php/84/include/php/ext/random /opt/xrpanel/php/84/include/php/ext/session /opt/xrpanel/php/84/include/php/ext/simplexml /opt/xrpanel/php/84/include/php/ext/sockets /opt/xrpanel/php/84/include/php/ext/sodium /opt/xrpanel/php/84/include/php/ext/spl /opt/xrpanel/php/84/include/php/ext/standard /opt/xrpanel/php/84/include/php/ext/xml /opt/xrpanel/php/84/include/php/main /opt/xrpanel/php/84/include/php/main/streams /opt/xrpanel/php/84/include/php/sapi /opt/xrpanel/php/84/include/php/sapi/cli /opt/xrpanel/php/84/lib /opt/xrpanel/php/84/lib/modules /opt/xrpanel/php/84/lib/php /opt/xrpanel/php/84/lib/php/build /opt/xrpanel/php/84/php /opt/xrpanel/php/84/php/man /opt/xrpanel/php/84/php/man/man1 /opt/xrpanel/php/84/php/man/man8 /opt/xrpanel/php/84/php/php /opt/xrpanel/php/84/php/php/fpm /opt/xrpanel/php/84/sbin /opt/xrpanel/php/lib

### Clean install from `rpm-r1`

Packages the system had to add:

```
freetype graphite2 harfbuzz libX11 libX11-common libXau libXpm libbrotli libicu libjpeg-turbo libpng libwebp libxcb libxslt libzip oniguruma
```

| Check | Result |
| --- | --- |
| `php -v` | PHP 8.4.29 (cli) (built: Dec 22 2026 02:37:15) (NTS) |
| `php-fpm -v` | PHP 8.4.29 (fpm-fcgi) (built: Dec 22 2026 02:37:15) (NTS) |
| The command line loads every module without a warning | ok |
| The FPM loads every module without a warning | ok |
| `php-fpm -t --fpm-config` | ok |
| `pcntl` is missing from the FPM | ok |
| `ffi` is missing from the command line | ok |
| `enable_dl` is off | ok |
| Every shared library is found | ok |
| An extension cannot be installed without its PHP | ok |

Command line modules: bcmath bz2 calendar Core ctype curl date dom exif fileinfo filter ftp gd gettext hash iconv intl json libxml mbstring mysqli mysqlnd openssl pcntl pcre PDO pdo_mysql pdo_sqlite Phar posix random readline Reflection session shmop SimpleXML soap sockets sodium SPL sqlite3 standard sysvmsg sysvsem sysvshm tokenizer xml xmlreader xmlwriter xsl Zend OPcache zip zlib

FPM modules: bcmath bz2 calendar cgi-fcgi Core ctype curl date dom exif fileinfo filter ftp gd gettext hash iconv intl json libxml mbstring mysqli mysqlnd openssl pcre PDO pdo_mysql pdo_sqlite Phar posix random Reflection session shmop SimpleXML soap sockets sodium SPL sqlite3 standard sysvmsg sysvsem sysvshm tokenizer xml xmlreader xmlwriter xsl Zend OPcache zip zlib

Left in `/opt` after removing the packages: nothing

## 3. Libraries in the base system

| For | Library | On a server | To build |
| --- | --- | --- | --- |
| sodium | libsodium | **missing** | missing |
| mbstring | oniguruma | baseos 6.9.6 | build only (crb 6.9.6) |
| zip | libzip | appstream 1.7.3 | build only (crb 1.7.3) |
| gd | libwebp | appstream 1.2.0 | appstream 1.2.0 |
| gd | libXpm | appstream 3.5.13 | appstream 3.5.13 |
| gd | libavif | **missing** | missing |
| password_hash | libargon2 | **missing** | missing |
| xsl | libxslt | appstream 1.1.34 | appstream 1.1.34 |
| curl | libcurl | baseos 7.76.1 | appstream 7.76.1 |
| pgsql | libpq | appstream 13.23 | appstream 13.23 |
| ldap | openldap | baseos 2.6.13 | appstream 2.6.13 |
| gmp | gmp | baseos 6.2.0 | appstream 6.2.0 |
| tidy | libtidy | **missing** | missing |
| imagick | ImageMagick-libs | **missing** | missing |
| memcached | libmemcached-awesome | **build only** (crb 1.1.0) | build only (crb 1.1.0) |
| memcached | libmemcached | **missing** | missing |
| memcached | libmemcached-libs | **missing** | missing |
| redis | lz4-libs | baseos 1.9.3 | appstream 1.9.3 |
| redis | libzstd | baseos 1.5.5 | appstream 1.5.5 |
| redis | liblzf | **missing** | missing |
| mongodb | snappy | baseos 1.1.8 | appstream 1.1.8 |
| mongodb | cyrus-sasl-lib | baseos 2.1.27 | appstream 2.1.27 |
| mongodb | utf8proc | appstream 2.6.1 | build only (crb 2.6.1) |
| mongodb | libbson | **missing** | missing |
| imap | uw-imap | **missing** | missing |
| imap | libc-client | **missing** | missing |
| enchant | enchant2 | appstream 2.2.15 | build only (crb 2.2.15) |
| snmp | net-snmp-libs | appstream 5.9.1 | appstream 5.9.1 |

## 4. SELinux labels

Policy: selinux-policy-targeted-38.1.86-1.el9.noarch. Not measured: the FPM running in enforcing mode.

| Path | Label |
| --- | --- |
| `/opt/xrpanel/php/84/sbin/php-fpm` | `system_u:object_r:bin_t:s0` |
| `/opt/xrpanel/php/84/bin/php` | `system_u:object_r:bin_t:s0` |
| `/opt/xrpanel/php/84/lib/modules/gd.so` | `system_u:object_r:lib_t:s0` |
| `/opt/xrpanel/php/84/etc/php.ini` | `system_u:object_r:etc_t:s0` |
| `/opt/xrpanel/php/84/etc/php.d/20-gd.ini` | `system_u:object_r:etc_t:s0` |
| `/opt/xrpanel/php/lib/libsodium.so.26` | `system_u:object_r:lib_t:s0` |
| `/usr/sbin/php-fpm` | `system_u:object_r:httpd_exec_t:s0` |
| `/opt/remi/php84/root/usr/sbin/php-fpm` | `system_u:object_r:bin_t:s0` |

## 5. Oldest processor

Emulated with qemu-x86_64 version 8.2.2 (Debian 1:8.2.2+ds-0ubuntu1.20), processor Nehalem. Packages of this image: x86_64.

| Check | Result |
| --- | --- |
| Control: a program with AVX2 is refused | ok |
| Work with every kind of extension, `opcache.jit=off` | ok 53 extensions |
| Work with every kind of extension, `opcache.jit=tracing` | ok 53 extensions |
| `php-fpm -v` | PHP 8.4.29 (fpm-fcgi) (built: Dec 22 2026 02:37:15) (NTS) |

## 6. SIGUSR2 after the package is replaced

| What | Result |
| --- | --- |
| The master runs as | gatesite |
| OPcache in the FPM | true |
| Installed release after the upgrade | xr-php84-8.4.29-2.el9.x86_64 |
| Binary of the master after the upgrade | `/opt/xrpanel/php/84/sbin/php-fpm (deleted)` |
| Binary of the master after SIGUSR2 | `/opt/xrpanel/php/84/sbin/php-fpm` |
| Same master process, still alive | yes |
| Request of 3 s that was running during the reload | 200 |
| Requests during the upgrade and six reloads | 6638 |
| Answers other than 200 | 0 (6638×200 ) |

## 7. What each PHP offers

Theirs: PHP 8.4.29 (cli) (built: Dec 15 2026 16:10:59) (NTS gcc x86_64)

Ours: PHP 8.4.29 (cli) (built: Dec 22 2026 02:37:15) (NTS)

| | Only Remi | Only ours |
| --- | --- | --- |
| extension | 0 | 0 |
| zend extension | 0 | 0 |
| function | 4 | 6 |
| class | 0 | 0 |
| constant | 0 | 8 |
| setting | 0 | 0 |
| password algorithm | 0 | 0 |
| hash algorithm | 0 | 0 |
| stream wrapper | 0 | 0 |
| stream transport | 0 | 0 |
| stream filter | 0 | 0 |
| gd | 1 | 0 |
| curl protocol | 0 | 0 |
| pdo driver | 0 | 0 |

FPM modules only in Remi: none

FPM modules only in ours: none

Our packages changed a file of theirs: no

Only in Remi (first 150 lines, the full list is in `only-remi.txt`):

```
function gd: imageavif
function gd: imagecreatefromavif
function intl: intltz_get_iana_id
function standard: chroot
gd AVIF Support
```

Only in ours (first 40 lines):

```
constant sodium: SODIUM_CRYPTO_AEAD_AEGIS128L_ABYTES
constant sodium: SODIUM_CRYPTO_AEAD_AEGIS128L_KEYBYTES
constant sodium: SODIUM_CRYPTO_AEAD_AEGIS128L_NPUBBYTES
constant sodium: SODIUM_CRYPTO_AEAD_AEGIS128L_NSECBYTES
constant sodium: SODIUM_CRYPTO_AEAD_AEGIS256_ABYTES
constant sodium: SODIUM_CRYPTO_AEAD_AEGIS256_KEYBYTES
constant sodium: SODIUM_CRYPTO_AEAD_AEGIS256_NPUBBYTES
constant sodium: SODIUM_CRYPTO_AEAD_AEGIS256_NSECBYTES
function sodium: sodium_crypto_aead_aegis128l_decrypt
function sodium: sodium_crypto_aead_aegis128l_encrypt
function sodium: sodium_crypto_aead_aegis128l_keygen
function sodium: sodium_crypto_aead_aegis256_decrypt
function sodium: sodium_crypto_aead_aegis256_encrypt
function sodium: sodium_crypto_aead_aegis256_keygen
```

