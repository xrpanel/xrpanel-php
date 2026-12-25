<?php

// Lists what a PHP offers, one fact on each line, to compare two of them. Only
// names: another version of a library is not a difference.

$lines = [];
foreach (get_loaded_extensions() as $name) {
    $lines[] = "extension $name";
    foreach (get_extension_funcs($name) ?: [] as $function) {
        $lines[] = "function $name: $function";
    }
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
$groups = [
    'zend extension' => get_loaded_extensions(true),
    'setting' => array_keys(ini_get_all()),
    'password algorithm' => password_algos(),
    'hash algorithm' => hash_algos(),
    'stream wrapper' => stream_get_wrappers(),
    'stream transport' => stream_get_transports(),
    'stream filter' => stream_get_filters(),
    'gd' => array_keys(gd_info(), true, true),
    'curl protocol' => curl_version()['protocols'],
    'pdo driver' => PDO::getAvailableDrivers(),
];
foreach ($groups as $group => $names) {
    foreach ($names as $name) {
        $lines[] = "$group $name";
    }
}
$lines = array_unique($lines);
sort($lines, SORT_STRING);
echo implode("\n", $lines), "\n";
