<?php
// Lists what a PHP build offers, one fact per line, to compare two builds.
// Values are left out on purpose: only names, so a different library
// version is not a difference.

$lines = [];
foreach (get_loaded_extensions() as $name) {
    $lines[] = "extension $name";
    foreach (get_extension_funcs($name) ?: [] as $function) {
        $lines[] = "function $name: $function";
    }
}
foreach (get_loaded_extensions(true) as $name) {
    $lines[] = "zend extension $name";
}
foreach ([...get_declared_classes(), ...get_declared_interfaces(), ...get_declared_traits()] as $class) {
    if ((new ReflectionClass($class))->isInternal()) {
        $lines[] = "class $class";
    }
}
foreach (get_defined_constants(true) as $group => $constants) {
    if ($group !== 'user') {
        foreach (array_keys($constants) as $constant) {
            $lines[] = "constant $group: $constant";
        }
    }
}
foreach (array_keys(ini_get_all()) as $setting) {
    $lines[] = "setting $setting";
}
foreach (password_algos() as $algorithm) {
    $lines[] = "password algorithm $algorithm";
}
foreach (hash_algos() as $algorithm) {
    $lines[] = "hash algorithm $algorithm";
}
foreach (stream_get_wrappers() as $wrapper) {
    $lines[] = "stream wrapper $wrapper";
}
foreach (stream_get_transports() as $transport) {
    $lines[] = "stream transport $transport";
}
foreach (stream_get_filters() as $filter) {
    $lines[] = "stream filter $filter";
}
if (function_exists('gd_info')) {
    foreach (gd_info() as $key => $value) {
        if ($value === true) {
            $lines[] = "gd $key";
        }
    }
}
if (function_exists('curl_version')) {
    foreach (curl_version()['protocols'] as $protocol) {
        $lines[] = "curl protocol $protocol";
    }
}
if (class_exists('PDO')) {
    foreach (PDO::getAvailableDrivers() as $driver) {
        $lines[] = "pdo driver $driver";
    }
}
sort($lines, SORT_STRING);
echo implode("\n", array_unique($lines)), "\n";
