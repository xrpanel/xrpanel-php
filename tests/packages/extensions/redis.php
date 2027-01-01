<?php

require __DIR__ . '/expect.php';

// A server only for this, in a directory of its own, and without the network.
$directory = sys_get_temp_dir() . '/redis-' . getmypid();
mkdir($directory, 0700);
$program = null;
foreach (['redis-server', 'valkey-server'] as $name) {
    $program ??= is_executable("/usr/bin/$name") ? "/usr/bin/$name" : null;
}
expect('there is a server to talk to', true, $program !== null);
$server = proc_open(
    [$program, '--port', '0', '--unixsocket', "$directory/sock", '--dir', $directory, '--save', '', '--daemonize', 'no'],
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

$redis = new Redis();
expect('it connects', true, $redis->connect("$directory/sock"));
expect('it answers', 'água', $redis->set('name', 'água') ? $redis->get('name') : null);

// The ways to write data: the ones of others are there when they are.
$page = ['title' => 'Início', 'body' => str_repeat('uma página ', 200)];
$writers = ['PHP' => Redis::SERIALIZER_PHP, 'JSON' => Redis::SERIALIZER_JSON];
foreach (['igbinary' => 'SERIALIZER_IGBINARY', 'msgpack' => 'SERIALIZER_MSGPACK'] as $extension => $constant) {
    expect("it can use $extension if it is there", extension_loaded($extension), defined("Redis::$constant"));
    if (defined("Redis::$constant")) {
        $writers[$extension] = constant("Redis::$constant");
    }
}
$packers = ['nothing' => Redis::COMPRESSION_NONE, 'lzf' => Redis::COMPRESSION_LZF, 'zstd' => Redis::COMPRESSION_ZSTD, 'lz4' => Redis::COMPRESSION_LZ4];
foreach ($writers as $writer => $option) {
    foreach ($packers as $packer => $compression) {
        $redis->setOption(Redis::OPT_SERIALIZER, $option);
        $redis->setOption(Redis::OPT_COMPRESSION, $compression);
        $redis->set('page', $page);
        expect("a page written by $writer and packed by $packer", $page, $redis->get('page'));
        if ($compression !== Redis::COMPRESSION_NONE) {
            expect("$packer makes it smaller", true, $redis->strlen('page') < 1000);
        }
    }
}

ini_set('session.save_handler', 'redis');
ini_set('session.save_path', "unix://$directory/sock");
ini_set('session.use_cookies', '0');
session_id('fedcba9876543210fedcba9876543210');
session_start(['use_strict_mode' => 0]);
$_SESSION['user'] = 'água';
session_write_close();
$_SESSION = [];
session_start(['use_strict_mode' => 0]);
expect('it keeps the sessions', 'água', $_SESSION['user'] ?? null);
session_write_close();
