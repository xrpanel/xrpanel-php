%global debug_package %{nil}
%global __os_install_post %{nil}
%global _build_id_links none
%global _unpackaged_files_terminate_build 0
%global __provides_exclude_from ^/opt/xrpanel/.*$
%global __requires_exclude ^libsodium\\.so.*$

Name: xr-php84
Version: 8.4.29
Release: 2.el10
Summary: PHP 8.4.29, installed next to the PHP of the system
License: PHP-3.01
URL: https://www.php.net/
Provides: xr-php84(api) = 20240924

%description
The command line, the FPM and the core of PHP 8.4.29, under /opt/xrpanel/php/84.

%package bcmath
Summary: The bcmath package of PHP 8.4.29
Requires: xr-php84 = 8.4.29-2.el10
%description bcmath
The bcmath package of PHP 8.4.29.

%package devel
Summary: The devel package of PHP 8.4.29
Requires: xr-php84 = 8.4.29-2.el10
%description devel
The devel package of PHP 8.4.29.

%package gd
Summary: The gd package of PHP 8.4.29
Requires: xr-php84 = 8.4.29-2.el10
%description gd
The gd package of PHP 8.4.29.

%package intl
Summary: The intl package of PHP 8.4.29
Requires: xr-php84 = 8.4.29-2.el10
%description intl
The intl package of PHP 8.4.29.

%package -n xr-lib-libsodium
Version: 1.0.22
Summary: libsodium for the PHP packages
License: ISC
%description -n xr-lib-libsodium
libsodium 1.0.22, private to the PHP packages.

%package mbstring
Summary: The mbstring package of PHP 8.4.29
Requires: xr-php84 = 8.4.29-2.el10
%description mbstring
The mbstring package of PHP 8.4.29.

%package mysqlnd
Summary: The mysqlnd package of PHP 8.4.29
Requires: xr-php84 = 8.4.29-2.el10
Requires: xr-php84-pdo = 8.4.29-2.el10
%description mysqlnd
The mysqlnd package of PHP 8.4.29.

%package opcache
Summary: The opcache package of PHP 8.4.29
Requires: xr-php84 = 8.4.29-2.el10
%description opcache
The opcache package of PHP 8.4.29.

%package pdo
Summary: The pdo package of PHP 8.4.29
Requires: xr-php84 = 8.4.29-2.el10
%description pdo
The pdo package of PHP 8.4.29.

%package soap
Summary: The soap package of PHP 8.4.29
Requires: xr-php84 = 8.4.29-2.el10
%description soap
The soap package of PHP 8.4.29.

%package sodium
Summary: The sodium package of PHP 8.4.29
Requires: xr-php84 = 8.4.29-2.el10
Requires: xr-lib-libsodium >= 1.0.22
%description sodium
The sodium package of PHP 8.4.29.

%package xml
Summary: The xml package of PHP 8.4.29
Requires: xr-php84 = 8.4.29-2.el10
%description xml
The xml package of PHP 8.4.29.

%package zip
Summary: The zip package of PHP 8.4.29
Requires: xr-php84 = 8.4.29-2.el10
%description zip
The zip package of PHP 8.4.29.

%install
mkdir -p %{buildroot}
cp -a /build/stage/. %{buildroot}/

%files
%dir /opt/xrpanel
%dir /opt/xrpanel/php
%dir /opt/xrpanel/php/84
%dir /opt/xrpanel/php/84/bin
%dir /opt/xrpanel/php/84/etc
%dir /opt/xrpanel/php/84/etc/php-fpm.d
%dir /opt/xrpanel/php/84/etc/php.d
%dir /opt/xrpanel/php/84/lib
%dir /opt/xrpanel/php/84/lib/modules
%dir /opt/xrpanel/php/84/lib/php
%dir /opt/xrpanel/php/84/php
%dir /opt/xrpanel/php/84/php/man
%dir /opt/xrpanel/php/84/php/man/man1
%dir /opt/xrpanel/php/84/php/man/man8
%dir /opt/xrpanel/php/84/php/php
%dir /opt/xrpanel/php/84/php/php/fpm
%dir /opt/xrpanel/php/84/sbin
/opt/xrpanel/php/84/bin/phar
/opt/xrpanel/php/84/bin/phar.phar
/opt/xrpanel/php/84/bin/php
%config(noreplace) /opt/xrpanel/php/84/etc/php.ini
/opt/xrpanel/php/84/php/man/man1/phar.1
/opt/xrpanel/php/84/php/man/man1/phar.phar.1
/opt/xrpanel/php/84/php/man/man1/php.1
/opt/xrpanel/php/84/php/man/man8/php-fpm.8
/opt/xrpanel/php/84/php/php/fpm/status.html
/opt/xrpanel/php/84/sbin/php-fpm

%files bcmath
/opt/xrpanel/php/84/lib/modules/bcmath.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/20-bcmath.ini

%files devel
%dir /opt/xrpanel/php/84/include
%dir /opt/xrpanel/php/84/include/php
%dir /opt/xrpanel/php/84/include/php/TSRM
%dir /opt/xrpanel/php/84/include/php/Zend
%dir /opt/xrpanel/php/84/include/php/Zend/Optimizer
%dir /opt/xrpanel/php/84/include/php/ext
%dir /opt/xrpanel/php/84/include/php/ext/curl
%dir /opt/xrpanel/php/84/include/php/ext/date
%dir /opt/xrpanel/php/84/include/php/ext/date/lib
%dir /opt/xrpanel/php/84/include/php/ext/dom
%dir /opt/xrpanel/php/84/include/php/ext/filter
%dir /opt/xrpanel/php/84/include/php/ext/gd
%dir /opt/xrpanel/php/84/include/php/ext/gd/libgd
%dir /opt/xrpanel/php/84/include/php/ext/hash
%dir /opt/xrpanel/php/84/include/php/ext/hash/xxhash
%dir /opt/xrpanel/php/84/include/php/ext/iconv
%dir /opt/xrpanel/php/84/include/php/ext/json
%dir /opt/xrpanel/php/84/include/php/ext/libxml
%dir /opt/xrpanel/php/84/include/php/ext/mbstring
%dir /opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl
%dir /opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl/mbfl
%dir /opt/xrpanel/php/84/include/php/ext/mysqli
%dir /opt/xrpanel/php/84/include/php/ext/mysqlnd
%dir /opt/xrpanel/php/84/include/php/ext/pcre
%dir /opt/xrpanel/php/84/include/php/ext/pcre/pcre2lib
%dir /opt/xrpanel/php/84/include/php/ext/pdo
%dir /opt/xrpanel/php/84/include/php/ext/phar
%dir /opt/xrpanel/php/84/include/php/ext/random
%dir /opt/xrpanel/php/84/include/php/ext/session
%dir /opt/xrpanel/php/84/include/php/ext/simplexml
%dir /opt/xrpanel/php/84/include/php/ext/sockets
%dir /opt/xrpanel/php/84/include/php/ext/sodium
%dir /opt/xrpanel/php/84/include/php/ext/spl
%dir /opt/xrpanel/php/84/include/php/ext/standard
%dir /opt/xrpanel/php/84/include/php/ext/xml
%dir /opt/xrpanel/php/84/include/php/main
%dir /opt/xrpanel/php/84/include/php/main/streams
%dir /opt/xrpanel/php/84/include/php/sapi
%dir /opt/xrpanel/php/84/include/php/sapi/cli
%dir /opt/xrpanel/php/84/lib/php/build
/opt/xrpanel/php/84/bin/php-config
/opt/xrpanel/php/84/bin/phpize
/opt/xrpanel/php/84/include/php/TSRM/TSRM.h
/opt/xrpanel/php/84/include/php/TSRM/tsrm_win32.h
/opt/xrpanel/php/84/include/php/Zend/Optimizer/zend_call_graph.h
/opt/xrpanel/php/84/include/php/Zend/Optimizer/zend_cfg.h
/opt/xrpanel/php/84/include/php/Zend/Optimizer/zend_dfg.h
/opt/xrpanel/php/84/include/php/Zend/Optimizer/zend_dump.h
/opt/xrpanel/php/84/include/php/Zend/Optimizer/zend_func_info.h
/opt/xrpanel/php/84/include/php/Zend/Optimizer/zend_inference.h
/opt/xrpanel/php/84/include/php/Zend/Optimizer/zend_optimizer.h
/opt/xrpanel/php/84/include/php/Zend/Optimizer/zend_ssa.h
/opt/xrpanel/php/84/include/php/Zend/Optimizer/zend_worklist.h
/opt/xrpanel/php/84/include/php/Zend/zend.h
/opt/xrpanel/php/84/include/php/Zend/zend_API.h
/opt/xrpanel/php/84/include/php/Zend/zend_alloc.h
/opt/xrpanel/php/84/include/php/Zend/zend_alloc_sizes.h
/opt/xrpanel/php/84/include/php/Zend/zend_arena.h
/opt/xrpanel/php/84/include/php/Zend/zend_ast.h
/opt/xrpanel/php/84/include/php/Zend/zend_atomic.h
/opt/xrpanel/php/84/include/php/Zend/zend_attributes.h
/opt/xrpanel/php/84/include/php/Zend/zend_attributes_arginfo.h
/opt/xrpanel/php/84/include/php/Zend/zend_bitset.h
/opt/xrpanel/php/84/include/php/Zend/zend_build.h
/opt/xrpanel/php/84/include/php/Zend/zend_builtin_functions.h
/opt/xrpanel/php/84/include/php/Zend/zend_builtin_functions_arginfo.h
/opt/xrpanel/php/84/include/php/Zend/zend_call_stack.h
/opt/xrpanel/php/84/include/php/Zend/zend_closures.h
/opt/xrpanel/php/84/include/php/Zend/zend_closures_arginfo.h
/opt/xrpanel/php/84/include/php/Zend/zend_compile.h
/opt/xrpanel/php/84/include/php/Zend/zend_config.h
/opt/xrpanel/php/84/include/php/Zend/zend_config.w32.h
/opt/xrpanel/php/84/include/php/Zend/zend_constants.h
/opt/xrpanel/php/84/include/php/Zend/zend_constants_arginfo.h
/opt/xrpanel/php/84/include/php/Zend/zend_cpuinfo.h
/opt/xrpanel/php/84/include/php/Zend/zend_dtrace.h
/opt/xrpanel/php/84/include/php/Zend/zend_enum.h
/opt/xrpanel/php/84/include/php/Zend/zend_enum_arginfo.h
/opt/xrpanel/php/84/include/php/Zend/zend_errors.h
/opt/xrpanel/php/84/include/php/Zend/zend_exceptions.h
/opt/xrpanel/php/84/include/php/Zend/zend_exceptions_arginfo.h
/opt/xrpanel/php/84/include/php/Zend/zend_execute.h
/opt/xrpanel/php/84/include/php/Zend/zend_extensions.h
/opt/xrpanel/php/84/include/php/Zend/zend_fibers.h
/opt/xrpanel/php/84/include/php/Zend/zend_fibers_arginfo.h
/opt/xrpanel/php/84/include/php/Zend/zend_float.h
/opt/xrpanel/php/84/include/php/Zend/zend_frameless_function.h
/opt/xrpanel/php/84/include/php/Zend/zend_gc.h
/opt/xrpanel/php/84/include/php/Zend/zend_gdb.h
/opt/xrpanel/php/84/include/php/Zend/zend_generators.h
/opt/xrpanel/php/84/include/php/Zend/zend_generators_arginfo.h
/opt/xrpanel/php/84/include/php/Zend/zend_globals.h
/opt/xrpanel/php/84/include/php/Zend/zend_globals_macros.h
/opt/xrpanel/php/84/include/php/Zend/zend_hash.h
/opt/xrpanel/php/84/include/php/Zend/zend_highlight.h
/opt/xrpanel/php/84/include/php/Zend/zend_hrtime.h
/opt/xrpanel/php/84/include/php/Zend/zend_inheritance.h
/opt/xrpanel/php/84/include/php/Zend/zend_ini.h
/opt/xrpanel/php/84/include/php/Zend/zend_ini_parser.h
/opt/xrpanel/php/84/include/php/Zend/zend_ini_scanner.h
/opt/xrpanel/php/84/include/php/Zend/zend_ini_scanner_defs.h
/opt/xrpanel/php/84/include/php/Zend/zend_interfaces.h
/opt/xrpanel/php/84/include/php/Zend/zend_interfaces_arginfo.h
/opt/xrpanel/php/84/include/php/Zend/zend_iterators.h
/opt/xrpanel/php/84/include/php/Zend/zend_language_parser.h
/opt/xrpanel/php/84/include/php/Zend/zend_language_scanner.h
/opt/xrpanel/php/84/include/php/Zend/zend_language_scanner_defs.h
/opt/xrpanel/php/84/include/php/Zend/zend_lazy_objects.h
/opt/xrpanel/php/84/include/php/Zend/zend_list.h
/opt/xrpanel/php/84/include/php/Zend/zend_llist.h
/opt/xrpanel/php/84/include/php/Zend/zend_long.h
/opt/xrpanel/php/84/include/php/Zend/zend_map_ptr.h
/opt/xrpanel/php/84/include/php/Zend/zend_max_execution_timer.h
/opt/xrpanel/php/84/include/php/Zend/zend_mmap.h
/opt/xrpanel/php/84/include/php/Zend/zend_modules.h
/opt/xrpanel/php/84/include/php/Zend/zend_multibyte.h
/opt/xrpanel/php/84/include/php/Zend/zend_multiply.h
/opt/xrpanel/php/84/include/php/Zend/zend_object_handlers.h
/opt/xrpanel/php/84/include/php/Zend/zend_objects.h
/opt/xrpanel/php/84/include/php/Zend/zend_objects_API.h
/opt/xrpanel/php/84/include/php/Zend/zend_observer.h
/opt/xrpanel/php/84/include/php/Zend/zend_operators.h
/opt/xrpanel/php/84/include/php/Zend/zend_portability.h
/opt/xrpanel/php/84/include/php/Zend/zend_property_hooks.h
/opt/xrpanel/php/84/include/php/Zend/zend_ptr_stack.h
/opt/xrpanel/php/84/include/php/Zend/zend_range_check.h
/opt/xrpanel/php/84/include/php/Zend/zend_signal.h
/opt/xrpanel/php/84/include/php/Zend/zend_smart_str.h
/opt/xrpanel/php/84/include/php/Zend/zend_smart_str_public.h
/opt/xrpanel/php/84/include/php/Zend/zend_smart_string.h
/opt/xrpanel/php/84/include/php/Zend/zend_smart_string_public.h
/opt/xrpanel/php/84/include/php/Zend/zend_sort.h
/opt/xrpanel/php/84/include/php/Zend/zend_stack.h
/opt/xrpanel/php/84/include/php/Zend/zend_stream.h
/opt/xrpanel/php/84/include/php/Zend/zend_string.h
/opt/xrpanel/php/84/include/php/Zend/zend_strtod.h
/opt/xrpanel/php/84/include/php/Zend/zend_strtod_int.h
/opt/xrpanel/php/84/include/php/Zend/zend_system_id.h
/opt/xrpanel/php/84/include/php/Zend/zend_type_info.h
/opt/xrpanel/php/84/include/php/Zend/zend_types.h
/opt/xrpanel/php/84/include/php/Zend/zend_variables.h
/opt/xrpanel/php/84/include/php/Zend/zend_verify_type_inference.h
/opt/xrpanel/php/84/include/php/Zend/zend_virtual_cwd.h
/opt/xrpanel/php/84/include/php/Zend/zend_vm.h
/opt/xrpanel/php/84/include/php/Zend/zend_vm_def.h
/opt/xrpanel/php/84/include/php/Zend/zend_vm_execute.h
/opt/xrpanel/php/84/include/php/Zend/zend_vm_handlers.h
/opt/xrpanel/php/84/include/php/Zend/zend_vm_opcodes.h
/opt/xrpanel/php/84/include/php/Zend/zend_vm_trace_handlers.h
/opt/xrpanel/php/84/include/php/Zend/zend_vm_trace_lines.h
/opt/xrpanel/php/84/include/php/Zend/zend_vm_trace_map.h
/opt/xrpanel/php/84/include/php/Zend/zend_weakrefs.h
/opt/xrpanel/php/84/include/php/Zend/zend_weakrefs_arginfo.h
/opt/xrpanel/php/84/include/php/ext/curl/php_curl.h
/opt/xrpanel/php/84/include/php/ext/date/lib/timelib.h
/opt/xrpanel/php/84/include/php/ext/date/lib/timelib_config.h
/opt/xrpanel/php/84/include/php/ext/date/php_date.h
/opt/xrpanel/php/84/include/php/ext/dom/dom_ce.h
/opt/xrpanel/php/84/include/php/ext/dom/namespace_compat.h
/opt/xrpanel/php/84/include/php/ext/dom/xml_common.h
/opt/xrpanel/php/84/include/php/ext/dom/xpath_callbacks.h
/opt/xrpanel/php/84/include/php/ext/filter/php_filter.h
/opt/xrpanel/php/84/include/php/ext/gd/libgd/bmp.h
/opt/xrpanel/php/84/include/php/ext/gd/libgd/gd.h
/opt/xrpanel/php/84/include/php/ext/gd/libgd/gd_errors.h
/opt/xrpanel/php/84/include/php/ext/gd/libgd/gd_intern.h
/opt/xrpanel/php/84/include/php/ext/gd/libgd/gd_io.h
/opt/xrpanel/php/84/include/php/ext/gd/libgd/gd_tga.h
/opt/xrpanel/php/84/include/php/ext/gd/libgd/gdcache.h
/opt/xrpanel/php/84/include/php/ext/gd/libgd/gdfontg.h
/opt/xrpanel/php/84/include/php/ext/gd/libgd/gdfontl.h
/opt/xrpanel/php/84/include/php/ext/gd/libgd/gdfontmb.h
/opt/xrpanel/php/84/include/php/ext/gd/libgd/gdfonts.h
/opt/xrpanel/php/84/include/php/ext/gd/libgd/gdfontt.h
/opt/xrpanel/php/84/include/php/ext/gd/libgd/gdhelpers.h
/opt/xrpanel/php/84/include/php/ext/gd/libgd/jisx0208.h
/opt/xrpanel/php/84/include/php/ext/gd/libgd/wbmp.h
/opt/xrpanel/php/84/include/php/ext/gd/php_gd.h
/opt/xrpanel/php/84/include/php/ext/hash/php_hash.h
/opt/xrpanel/php/84/include/php/ext/hash/php_hash_adler32.h
/opt/xrpanel/php/84/include/php/ext/hash/php_hash_crc32.h
/opt/xrpanel/php/84/include/php/ext/hash/php_hash_fnv.h
/opt/xrpanel/php/84/include/php/ext/hash/php_hash_gost.h
/opt/xrpanel/php/84/include/php/ext/hash/php_hash_haval.h
/opt/xrpanel/php/84/include/php/ext/hash/php_hash_joaat.h
/opt/xrpanel/php/84/include/php/ext/hash/php_hash_md.h
/opt/xrpanel/php/84/include/php/ext/hash/php_hash_murmur.h
/opt/xrpanel/php/84/include/php/ext/hash/php_hash_ripemd.h
/opt/xrpanel/php/84/include/php/ext/hash/php_hash_sha.h
/opt/xrpanel/php/84/include/php/ext/hash/php_hash_sha3.h
/opt/xrpanel/php/84/include/php/ext/hash/php_hash_snefru.h
/opt/xrpanel/php/84/include/php/ext/hash/php_hash_tiger.h
/opt/xrpanel/php/84/include/php/ext/hash/php_hash_whirlpool.h
/opt/xrpanel/php/84/include/php/ext/hash/php_hash_xxhash.h
/opt/xrpanel/php/84/include/php/ext/hash/xxhash/xxhash.h
/opt/xrpanel/php/84/include/php/ext/iconv/php_iconv.h
/opt/xrpanel/php/84/include/php/ext/json/php_json.h
/opt/xrpanel/php/84/include/php/ext/json/php_json_parser.h
/opt/xrpanel/php/84/include/php/ext/json/php_json_scanner.h
/opt/xrpanel/php/84/include/php/ext/libxml/php_libxml.h
/opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl/config.h
/opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl/mbfl/eaw_table.h
/opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl/mbfl/mbfilter.h
/opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl/mbfl/mbfilter_8bit.h
/opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl/mbfl/mbfilter_pass.h
/opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl/mbfl/mbfilter_wchar.h
/opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl/mbfl/mbfl_consts.h
/opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl/mbfl/mbfl_convert.h
/opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl/mbfl/mbfl_defs.h
/opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl/mbfl/mbfl_encoding.h
/opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl/mbfl/mbfl_filter_output.h
/opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl/mbfl/mbfl_language.h
/opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl/mbfl/mbfl_memory_device.h
/opt/xrpanel/php/84/include/php/ext/mbstring/libmbfl/mbfl/mbfl_string.h
/opt/xrpanel/php/84/include/php/ext/mbstring/mbstring.h
/opt/xrpanel/php/84/include/php/ext/mbstring/php_mbregex.h
/opt/xrpanel/php/84/include/php/ext/mbstring/php_onig_compat.h
/opt/xrpanel/php/84/include/php/ext/mysqli/mysqli_mysqlnd.h
/opt/xrpanel/php/84/include/php/ext/mysqli/php_mysqli_structs.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/config-win.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysql_float_to_double.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_alloc.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_auth.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_block_alloc.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_charset.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_commands.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_connection.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_debug.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_enum_n_def.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_ext_plugin.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_libmysql_compat.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_plugin.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_portability.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_priv.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_protocol_frame_codec.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_ps.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_read_buffer.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_result.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_result_meta.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_reverse_api.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_statistics.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_structs.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_vio.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/mysqlnd_wireprotocol.h
/opt/xrpanel/php/84/include/php/ext/mysqlnd/php_mysqlnd.h
/opt/xrpanel/php/84/include/php/ext/pcre/pcre2lib/config.h
/opt/xrpanel/php/84/include/php/ext/pcre/pcre2lib/pcre2.h
/opt/xrpanel/php/84/include/php/ext/pcre/pcre2lib/pcre2_internal.h
/opt/xrpanel/php/84/include/php/ext/pcre/pcre2lib/pcre2_intmodedep.h
/opt/xrpanel/php/84/include/php/ext/pcre/pcre2lib/pcre2_jit_neon_inc.h
/opt/xrpanel/php/84/include/php/ext/pcre/pcre2lib/pcre2_jit_simd_inc.h
/opt/xrpanel/php/84/include/php/ext/pcre/pcre2lib/pcre2_ucp.h
/opt/xrpanel/php/84/include/php/ext/pcre/php_pcre.h
/opt/xrpanel/php/84/include/php/ext/pdo/pdo_sql_parser.h
/opt/xrpanel/php/84/include/php/ext/pdo/php_pdo.h
/opt/xrpanel/php/84/include/php/ext/pdo/php_pdo_driver.h
/opt/xrpanel/php/84/include/php/ext/pdo/php_pdo_error.h
/opt/xrpanel/php/84/include/php/ext/phar/php_phar.h
/opt/xrpanel/php/84/include/php/ext/random/php_random.h
/opt/xrpanel/php/84/include/php/ext/random/php_random_csprng.h
/opt/xrpanel/php/84/include/php/ext/random/php_random_uint128.h
/opt/xrpanel/php/84/include/php/ext/session/mod_files.h
/opt/xrpanel/php/84/include/php/ext/session/mod_user.h
/opt/xrpanel/php/84/include/php/ext/session/php_session.h
/opt/xrpanel/php/84/include/php/ext/simplexml/php_simplexml.h
/opt/xrpanel/php/84/include/php/ext/simplexml/php_simplexml_exports.h
/opt/xrpanel/php/84/include/php/ext/sockets/php_sockets.h
/opt/xrpanel/php/84/include/php/ext/sodium/php_libsodium.h
/opt/xrpanel/php/84/include/php/ext/spl/php_spl.h
/opt/xrpanel/php/84/include/php/ext/spl/spl_array.h
/opt/xrpanel/php/84/include/php/ext/spl/spl_directory.h
/opt/xrpanel/php/84/include/php/ext/spl/spl_dllist.h
/opt/xrpanel/php/84/include/php/ext/spl/spl_exceptions.h
/opt/xrpanel/php/84/include/php/ext/spl/spl_fixedarray.h
/opt/xrpanel/php/84/include/php/ext/spl/spl_functions.h
/opt/xrpanel/php/84/include/php/ext/spl/spl_heap.h
/opt/xrpanel/php/84/include/php/ext/spl/spl_iterators.h
/opt/xrpanel/php/84/include/php/ext/spl/spl_observer.h
/opt/xrpanel/php/84/include/php/ext/standard/base64.h
/opt/xrpanel/php/84/include/php/ext/standard/basic_functions.h
/opt/xrpanel/php/84/include/php/ext/standard/basic_functions_arginfo.h
/opt/xrpanel/php/84/include/php/ext/standard/crc32.h
/opt/xrpanel/php/84/include/php/ext/standard/crc32_x86.h
/opt/xrpanel/php/84/include/php/ext/standard/credits.h
/opt/xrpanel/php/84/include/php/ext/standard/credits_ext.h
/opt/xrpanel/php/84/include/php/ext/standard/credits_sapi.h
/opt/xrpanel/php/84/include/php/ext/standard/crypt_blowfish.h
/opt/xrpanel/php/84/include/php/ext/standard/crypt_freesec.h
/opt/xrpanel/php/84/include/php/ext/standard/css.h
/opt/xrpanel/php/84/include/php/ext/standard/datetime.h
/opt/xrpanel/php/84/include/php/ext/standard/dir_arginfo.h
/opt/xrpanel/php/84/include/php/ext/standard/dl.h
/opt/xrpanel/php/84/include/php/ext/standard/dl_arginfo.h
/opt/xrpanel/php/84/include/php/ext/standard/exec.h
/opt/xrpanel/php/84/include/php/ext/standard/file.h
/opt/xrpanel/php/84/include/php/ext/standard/file_arginfo.h
/opt/xrpanel/php/84/include/php/ext/standard/flock_compat.h
/opt/xrpanel/php/84/include/php/ext/standard/fsock.h
/opt/xrpanel/php/84/include/php/ext/standard/head.h
/opt/xrpanel/php/84/include/php/ext/standard/html.h
/opt/xrpanel/php/84/include/php/ext/standard/html_tables.h
/opt/xrpanel/php/84/include/php/ext/standard/info.h
/opt/xrpanel/php/84/include/php/ext/standard/md5.h
/opt/xrpanel/php/84/include/php/ext/standard/pack.h
/opt/xrpanel/php/84/include/php/ext/standard/pageinfo.h
/opt/xrpanel/php/84/include/php/ext/standard/password_arginfo.h
/opt/xrpanel/php/84/include/php/ext/standard/php_array.h
/opt/xrpanel/php/84/include/php/ext/standard/php_assert.h
/opt/xrpanel/php/84/include/php/ext/standard/php_browscap.h
/opt/xrpanel/php/84/include/php/ext/standard/php_crypt.h
/opt/xrpanel/php/84/include/php/ext/standard/php_crypt_r.h
/opt/xrpanel/php/84/include/php/ext/standard/php_dir.h
/opt/xrpanel/php/84/include/php/ext/standard/php_dir_int.h
/opt/xrpanel/php/84/include/php/ext/standard/php_dns.h
/opt/xrpanel/php/84/include/php/ext/standard/php_ext_syslog.h
/opt/xrpanel/php/84/include/php/ext/standard/php_filestat.h
/opt/xrpanel/php/84/include/php/ext/standard/php_fopen_wrappers.h
/opt/xrpanel/php/84/include/php/ext/standard/php_http.h
/opt/xrpanel/php/84/include/php/ext/standard/php_image.h
/opt/xrpanel/php/84/include/php/ext/standard/php_incomplete_class.h
/opt/xrpanel/php/84/include/php/ext/standard/php_mail.h
/opt/xrpanel/php/84/include/php/ext/standard/php_math.h
/opt/xrpanel/php/84/include/php/ext/standard/php_math_round_mode.h
/opt/xrpanel/php/84/include/php/ext/standard/php_net.h
/opt/xrpanel/php/84/include/php/ext/standard/php_password.h
/opt/xrpanel/php/84/include/php/ext/standard/php_smart_string.h
/opt/xrpanel/php/84/include/php/ext/standard/php_smart_string_public.h
/opt/xrpanel/php/84/include/php/ext/standard/php_standard.h
/opt/xrpanel/php/84/include/php/ext/standard/php_string.h
/opt/xrpanel/php/84/include/php/ext/standard/php_uuencode.h
/opt/xrpanel/php/84/include/php/ext/standard/php_var.h
/opt/xrpanel/php/84/include/php/ext/standard/php_versioning.h
/opt/xrpanel/php/84/include/php/ext/standard/proc_open.h
/opt/xrpanel/php/84/include/php/ext/standard/quot_print.h
/opt/xrpanel/php/84/include/php/ext/standard/scanf.h
/opt/xrpanel/php/84/include/php/ext/standard/sha1.h
/opt/xrpanel/php/84/include/php/ext/standard/streamsfuncs.h
/opt/xrpanel/php/84/include/php/ext/standard/url.h
/opt/xrpanel/php/84/include/php/ext/standard/url_scanner_ex.h
/opt/xrpanel/php/84/include/php/ext/standard/user_filters_arginfo.h
/opt/xrpanel/php/84/include/php/ext/standard/winver.h
/opt/xrpanel/php/84/include/php/ext/xml/expat_compat.h
/opt/xrpanel/php/84/include/php/ext/xml/php_xml.h
/opt/xrpanel/php/84/include/php/main/SAPI.h
/opt/xrpanel/php/84/include/php/main/build-defs.h
/opt/xrpanel/php/84/include/php/main/fastcgi.h
/opt/xrpanel/php/84/include/php/main/fopen_wrappers.h
/opt/xrpanel/php/84/include/php/main/http_status_codes.h
/opt/xrpanel/php/84/include/php/main/main_arginfo.h
/opt/xrpanel/php/84/include/php/main/php.h
/opt/xrpanel/php/84/include/php/main/php_compat.h
/opt/xrpanel/php/84/include/php/main/php_config.h
/opt/xrpanel/php/84/include/php/main/php_content_types.h
/opt/xrpanel/php/84/include/php/main/php_getopt.h
/opt/xrpanel/php/84/include/php/main/php_globals.h
/opt/xrpanel/php/84/include/php/main/php_ini.h
/opt/xrpanel/php/84/include/php/main/php_ini_builder.h
/opt/xrpanel/php/84/include/php/main/php_main.h
/opt/xrpanel/php/84/include/php/main/php_memory_streams.h
/opt/xrpanel/php/84/include/php/main/php_network.h
/opt/xrpanel/php/84/include/php/main/php_odbc_utils.h
/opt/xrpanel/php/84/include/php/main/php_open_temporary_file.h
/opt/xrpanel/php/84/include/php/main/php_output.h
/opt/xrpanel/php/84/include/php/main/php_reentrancy.h
/opt/xrpanel/php/84/include/php/main/php_scandir.h
/opt/xrpanel/php/84/include/php/main/php_streams.h
/opt/xrpanel/php/84/include/php/main/php_syslog.h
/opt/xrpanel/php/84/include/php/main/php_ticks.h
/opt/xrpanel/php/84/include/php/main/php_variables.h
/opt/xrpanel/php/84/include/php/main/php_version.h
/opt/xrpanel/php/84/include/php/main/rfc1867.h
/opt/xrpanel/php/84/include/php/main/snprintf.h
/opt/xrpanel/php/84/include/php/main/spprintf.h
/opt/xrpanel/php/84/include/php/main/streams/php_stream_context.h
/opt/xrpanel/php/84/include/php/main/streams/php_stream_filter_api.h
/opt/xrpanel/php/84/include/php/main/streams/php_stream_glob_wrapper.h
/opt/xrpanel/php/84/include/php/main/streams/php_stream_mmap.h
/opt/xrpanel/php/84/include/php/main/streams/php_stream_plain_wrapper.h
/opt/xrpanel/php/84/include/php/main/streams/php_stream_transport.h
/opt/xrpanel/php/84/include/php/main/streams/php_stream_userspace.h
/opt/xrpanel/php/84/include/php/main/streams/php_streams_int.h
/opt/xrpanel/php/84/include/php/main/streams/userspace_arginfo.h
/opt/xrpanel/php/84/include/php/sapi/cli/cli.h
/opt/xrpanel/php/84/lib/php/build/Makefile.global
/opt/xrpanel/php/84/lib/php/build/ax_check_compile_flag.m4
/opt/xrpanel/php/84/lib/php/build/ax_gcc_func_attribute.m4
/opt/xrpanel/php/84/lib/php/build/config.guess
/opt/xrpanel/php/84/lib/php/build/config.sub
/opt/xrpanel/php/84/lib/php/build/gen_stub.php
/opt/xrpanel/php/84/lib/php/build/libtool.m4
/opt/xrpanel/php/84/lib/php/build/ltmain.sh
/opt/xrpanel/php/84/lib/php/build/php.m4
/opt/xrpanel/php/84/lib/php/build/php_cxx_compile_stdcxx.m4
/opt/xrpanel/php/84/lib/php/build/phpize.m4
/opt/xrpanel/php/84/lib/php/build/pkg.m4
/opt/xrpanel/php/84/lib/php/build/run-tests.php
/opt/xrpanel/php/84/lib/php/build/shtool
/opt/xrpanel/php/84/php/man/man1/php-config.1
/opt/xrpanel/php/84/php/man/man1/phpize.1

%files gd
/opt/xrpanel/php/84/lib/modules/gd.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/20-gd.ini

%files intl
/opt/xrpanel/php/84/lib/modules/intl.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/20-intl.ini

%files -n xr-lib-libsodium
%dir /opt/xrpanel
%dir /opt/xrpanel/php
%dir /opt/xrpanel/php/lib
/opt/xrpanel/php/lib/libsodium.so
/opt/xrpanel/php/lib/libsodium.so.26
/opt/xrpanel/php/lib/libsodium.so.26.4.0

%files mbstring
/opt/xrpanel/php/84/lib/modules/mbstring.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/20-mbstring.ini

%files mysqlnd
/opt/xrpanel/php/84/lib/modules/mysqlnd.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/20-mysqlnd.ini
/opt/xrpanel/php/84/lib/modules/mysqli.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/30-mysqli.ini
/opt/xrpanel/php/84/lib/modules/pdo_mysql.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/30-pdo_mysql.ini

%files opcache
/opt/xrpanel/php/84/lib/modules/opcache.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/10-opcache.ini

%files pdo
/opt/xrpanel/php/84/lib/modules/pdo.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/20-pdo.ini
/opt/xrpanel/php/84/lib/modules/sqlite3.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/20-sqlite3.ini
/opt/xrpanel/php/84/lib/modules/pdo_sqlite.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/30-pdo_sqlite.ini

%files soap
/opt/xrpanel/php/84/lib/modules/soap.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/20-soap.ini

%files sodium
/opt/xrpanel/php/84/lib/modules/sodium.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/20-sodium.ini

%files xml
/opt/xrpanel/php/84/lib/modules/dom.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/20-dom.ini
/opt/xrpanel/php/84/lib/modules/simplexml.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/20-simplexml.ini
/opt/xrpanel/php/84/lib/modules/xml.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/20-xml.ini
/opt/xrpanel/php/84/lib/modules/xmlwriter.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/20-xmlwriter.ini
/opt/xrpanel/php/84/lib/modules/xmlreader.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/30-xmlreader.ini
/opt/xrpanel/php/84/lib/modules/xsl.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/30-xsl.ini

%files zip
/opt/xrpanel/php/84/lib/modules/zip.so
%config(noreplace) /opt/xrpanel/php/84/etc/php.d/20-zip.ini

