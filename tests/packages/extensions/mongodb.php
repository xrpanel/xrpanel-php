<?php

require __DIR__ . '/expect.php';

use MongoDB\BSON\Document;
use MongoDB\Driver\Command;
use MongoDB\Driver\Manager;
use MongoDB\Driver\ServerApi;

$page = ['title' => 'água', 'size' => 1.5, 'tags' => ['a', 'b'], 'when' => new MongoDB\BSON\UTCDateTime(1)];
$written = Document::fromPHP($page);
expect(
    'it writes what the server reads',
    '{ "title" : "água", "size" : 1.5, "tags" : [ "a", "b" ], "when" : { "$date" : "1970-01-01T00:00:00.001Z" } }',
    $written->toRelaxedExtendedJSON(),
);
expect('and reads it back', 'água', Document::fromBSON((string) $written)->get('title'));

ob_start();
(new ReflectionExtension('mongodb'))->info();
$about = ob_get_clean();
foreach (['libmongoc SSL', 'libmongoc SRV', 'libmongoc crypto system profile'] as $part) {
    expect("it was made with $part", 1, preg_match("/^$part => enabled$/m", $about));
}

// AlmaLinux does not have the server. This is one that only says what was
// asked, and how it was packed: enough to see the two sides understand each
// other.
$directory = sys_get_temp_dir() . '/mongodb-' . getmypid();
mkdir($directory, 0700);
$listen = stream_socket_server("unix://$directory/mongodb.sock");
$parent = getmypid();
$child = pcntl_fork();
if ($child === 0) {
    $read = function ($connection, int $size): string {
        $data = '';
        while (strlen($data) < $size && ($part = fread($connection, $size - strlen($data)))) {
            $data .= $part;
        }
        return $data;
    };
    $connections = [];
    while (posix_getppid() === $parent) {
        $ready = [$listen, ...$connections];
        $none = null;
        if (!stream_select($ready, $none, $none, 1)) {
            continue;
        }
        foreach ($ready as $connection) {
            if ($connection === $listen) {
                $connections[] = stream_socket_accept($listen);
                continue;
            }
            $header = $read($connection, 16);
            if (strlen($header) < 16) {
                unset($connections[array_search($connection, $connections, true)]);
                continue;
            }
            ['size' => $size, 'id' => $id, 'kind' => $kind] = unpack('Vsize/Vid/Vto/Vkind', $header);
            $body = $read($connection, $size - 16);
            // 2012 is a packed message, and the byte after the two numbers says
            // by whom. 2013 is one as it is: flags, a byte and the document.
            $answer = ['ok' => 1];
            if ($kind === 2012) {
                $answer['packed'] = ord($body[8]);
            } elseif ($kind === 2013 && isset(($asked = Document::fromBSON(substr($body, 5, unpack('V', $body, 5)[1])))['hello'])) {
                $answer += [
                    'isWritablePrimary' => true, 'maxBsonObjectSize' => 16777216, 'maxMessageSizeBytes' => 48000000,
                    'maxWriteBatchSize' => 100000, 'minWireVersion' => 0, 'maxWireVersion' => 25,
                    'compression' => isset($asked['compression']) ? $asked['compression']->toPHP(['root' => 'array']) : [],
                ];
            } elseif ($kind === 2013) {
                $answer['asked'] = $asked;
            }
            $answer = "\0\0\0\0\0" . Document::fromPHP($answer);
            fwrite($connection, pack('V4', 16 + strlen($answer), 1, $id, 2013) . $answer);
        }
    }
    posix_kill(getmypid(), SIGKILL);
}
register_shutdown_function(function () use ($child, $directory) {
    posix_kill($child, SIGKILL);
    pcntl_waitpid($child, $status);
    array_map('unlink', glob("$directory/*"));
    rmdir($directory);
});

$address = 'mongodb://' . rawurlencode("$directory/mongodb.sock") . '/';
$ask = fn (string $options, array $command) => (new Manager("$address?serverSelectionTimeoutMS=5000$options", [], ['serverApi' => new ServerApi('1')]))
    ->executeCommand('site', new Command($command))->toArray()[0];
expect('it asks, and understands the answer', 'água', $ask('', ['ping' => 'água'])->asked->ping);
foreach (['snappy' => 1, 'zlib' => 2, 'zstd' => 3] as $packer => $number) {
    expect("it packs with $packer", $number, $ask("&compressors=$packer", ['ping' => 1])->packed ?? null);
}

$told = null;
try {
    (new Manager("mongodb://" . rawurlencode("$directory/nobody.sock") . '/?serverSelectionTimeoutMS=200'))->executeCommand('site', new Command(['ping' => 1]));
} catch (MongoDB\Driver\Exception\ConnectionTimeoutException $error) {
    $told = $error::class;
}
expect('it says when nobody is there', MongoDB\Driver\Exception\ConnectionTimeoutException::class, $told);
