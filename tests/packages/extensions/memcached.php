<?php

require __DIR__ . '/expect.php';

// A server only for this, in a directory of its own, and without the network.
$directory = sys_get_temp_dir() . '/memcached-' . getmypid();
mkdir($directory, 0700);
$server = proc_open(
    ['/usr/bin/memcached', '-u', 'root', '-s', "$directory/sock"],
    [1 => ['file', "$directory/log", 'w'], 2 => ['file', "$directory/log", 'a']],
    $pipes,
);
register_shutdown_function(function () use ($server, $directory) {
    proc_terminate($server);
    proc_close($server);
    array_map('unlink', glob("$directory/*"));
    rmdir($directory);
});
for ($i = 0; $i < 100 && !file_exists("$directory/sock"); $i++) {
    usleep(50_000);
}

$memcached = new Memcached();
$memcached->addServer("$directory/sock", 0);
expect('it answers', 'água', $memcached->set('name', 'água') ? $memcached->get('name') : null);
expect('what is not there', [false, Memcached::RES_NOTFOUND], [$memcached->get('other'), $memcached->getResultCode()]);
expect_library('libmemcached');

// The ways to write data: the ones of others are there when they are.
$page = ['title' => 'Início', 'body' => str_repeat('uma página ', 200)];
$writers = ['PHP' => Memcached::SERIALIZER_PHP, 'JSON' => Memcached::SERIALIZER_JSON_ARRAY];
foreach (['igbinary' => Memcached::HAVE_IGBINARY, 'msgpack' => Memcached::HAVE_MSGPACK] as $extension => $has) {
    expect("it can use $extension if it is there", extension_loaded($extension), $has);
    if ($has) {
        $writers[$extension] = constant('Memcached::SERIALIZER_' . strtoupper($extension));
    }
}
$packers = ['fastlz' => Memcached::COMPRESSION_FASTLZ, 'zlib' => Memcached::COMPRESSION_ZLIB, 'zstd' => Memcached::COMPRESSION_ZSTD];
foreach ($writers as $writer => $option) {
    foreach ($packers as $packer => $compression) {
        expect("it has $writer", true, $memcached->setOption(Memcached::OPT_SERIALIZER, $option));
        expect("it has $packer", true, $memcached->setOption(Memcached::OPT_COMPRESSION_TYPE, $compression));
        $memcached->flush();
        $memcached->set('page', $page);
        expect("a page written by $writer and packed by $packer", $page, $memcached->get('page'));
    }
}

ini_set('session.save_handler', 'memcached');
ini_set('session.save_path', "$directory/sock:0");
ini_set('session.use_cookies', '0');
session_id('fedcba9876543210fedcba9876543210');
session_start(['use_strict_mode' => 0]);
$_SESSION['user'] = 'água';
session_write_close();
$_SESSION = [];
session_start(['use_strict_mode' => 0]);
expect('it keeps the sessions', 'água', $_SESSION['user'] ?? null);
session_write_close();
