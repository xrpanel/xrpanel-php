<?php

require __DIR__ . '/expect.php';

// The encoder is not free, so there is no encoded file here to run. This is
// what the loader does with everything else.
$run = function (array $options, string $program): string {
    $process = proc_open([PHP_BINARY, ...$options, '-r', $program], [1 => ['pipe', 'w'], 2 => ['redirect', 1]], $pipes);
    $output = stream_get_contents($pipes[1]);
    proc_close($process);
    return $output;
};

expect('the first Zend extension', 'the ionCube PHP Loader', get_loaded_extensions(true)[0]);
expect('its version', true, ioncube_loader_iversion() >= 150501);
expect('an ordinary page is not encoded', false, ioncube_file_is_encoded());
expect('it has no license of a program', false, ioncube_license_properties());

// Up to PHP 8.4, opcache is only there when they are all together.
if (function_exists('opcache_get_status')) {
    // Ordinary pages still stay in the memory of opcache.
    expect('opcache works with it', true, opcache_is_script_cached(__FILE__));
    // The compiler to machine code does not: PHP turns it off, and says so. It is
    // off in PHP from the start, and then there is nothing to say.
    $asked = ['-d', 'opcache.enable_cli=1', '-d', 'opcache.jit_buffer_size=16M', '-d', 'display_errors=1', '-d', 'opcache.jit=tracing'];
    $state = 'echo json_encode(opcache_get_status()["jit"]["on"]);';
    expect('the compiler is turned off', true, str_ends_with($output = $run($asked, $state), 'false'));
    expect('and PHP says so', true, str_contains($output, 'JIT is incompatible'));
    expect('nobody asked for it, and nothing is said', 'false', $run(['-d', 'opcache.enable_cli=1', '-d', 'display_errors=1'], $state));
}

// It has two functions of its own for files, and both stop where the others do.
$directory = sys_get_temp_dir() . '/ioncube-' . getmypid();
mkdir("$directory/site", 0700, true);
file_put_contents("$directory/outside", 'secret');
$program = '
    $site = ' . var_export("$directory/site", true) . ';
    echo ioncube_write_file("$site/mine", "text", false), ioncube_read_file("$site/mine");
    echo " ", @ioncube_write_file("$site/../outside", "changed", false);
    echo " ", @ioncube_read_file("$site/../outside");
';
expect('its own files', '0text 0 secret', $run([], str_replace('"changed"', '"secret"', $program)));
expect('not the ones of others', 1, preg_match('/^0text [1-9] [1-9]$/', $run(['-d', "open_basedir=$directory/site"], $program)));
expect('the file is as it was', 'secret', file_get_contents("$directory/outside"));
array_map('unlink', ["$directory/site/mine", "$directory/outside"]);
array_map('rmdir', ["$directory/site", $directory]);
