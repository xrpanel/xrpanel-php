<?php

// Asks for a script without a pause, eight requests at a time, until a file
// appears. It is one program from the beginning to the end: the packages can
// be changed under it.
//
//   php load.php SOCKET SCRIPT STOP
//
// Prints how many answers were good, how many were not, and why; and the
// longest that a request waited.

require __DIR__ . '/fcgi.php';

[, $socket, $script, $stop] = $argv;
$request = fcgi_request($script);
$good = 0;
$bad = [];
$open = [];
$longest = 0.0;

while (true) {
    clearstatcache();
    $stopping = file_exists($stop);
    while (!$stopping && count($open) < 8) {
        $connection = @stream_socket_client("unix://$socket", $code, $error, 10);
        if (!$connection) {
            $bad["no connection: $error"] = ($bad["no connection: $error"] ?? 0) + 1;
            usleep(1000);
            break;
        }
        fwrite($connection, $request);
        $open[(int) $connection] = [$connection, new FcgiAnswer(), microtime(true)];
    }
    if ($open === []) {
        if ($stopping) {
            break;
        }
        continue;
    }
    $ready = array_column($open, 0);
    $none = null;
    if (stream_select($ready, $none, $none, 30) === 0) {
        $bad['no answer in 30 seconds'] = count($open);
        break;
    }
    foreach ($ready as $connection) {
        [, $answer, $since] = $open[(int) $connection];
        $bytes = fread($connection, 65536);
        if ($bytes !== false && $bytes !== '') {
            $answer->read($bytes);
            if (!$answer->ended) {
                continue;
            }
        }
        $problem = $answer->problem() ?? ($answer->body() === '' ? 'an empty page' : null);
        if ($problem === null) {
            $good++;
        } else {
            $bad[$problem] = ($bad[$problem] ?? 0) + 1;
        }
        $longest = max($longest, microtime(true) - $since);
        unset($open[(int) $connection]);
        fclose($connection);
    }
}

echo "good $good\nbad ", array_sum($bad), "\n";
printf("longest wait %.1f s\n", $longest);
foreach ($bad as $why => $times) {
    echo "$times times: $why\n";
}
