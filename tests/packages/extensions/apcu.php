<?php

require __DIR__ . '/expect.php';

// It is off on the command line, and on in the FPM. This starts another PHP
// with it on, that asks the same questions.
if (!apcu_enabled()) {
    $code = 0;
    passthru(escapeshellarg(PHP_BINARY) . ' -d apc.enable_cli=1 ' . escapeshellarg(__FILE__), $code);
    exit($code);
}
expect('it keeps', true, apcu_store('site', ['name' => 'água', 'visits' => 1]));
expect('it gives back', ['name' => 'água', 'visits' => 1], apcu_fetch('site'));
apcu_store('visits', 41);
expect('it counts', 42, apcu_inc('visits'));
expect('it lists', ['visits'], array_keys(iterator_to_array(new APCUIterator('/^vis/'))));
expect('it forgets', [true, false], [apcu_delete('site'), apcu_exists('site')]);
