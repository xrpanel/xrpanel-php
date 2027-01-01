<?php

require __DIR__ . '/expect.php';

// Run with opcache.enable_cli=1, opcache.jit=tracing and memory for it, or with
// opcache.jit=disable, next to the loader of ionCube.
$status = opcache_get_status();
expect('it is on', true, $status['opcache_enabled']);
expect('it keeps this script', true, isset($status['scripts'][__FILE__]));
expect('the compiler to machine code was built, and starts', !extension_loaded('ionCube Loader'), $status['jit']['on']);
