<?php

// Asks an FPM for a script, as a web server does, and prints the answer.
//
//   php fastcgi.php SOCKET SCRIPT
//
// Ends with an error if the FPM does not answer with 200.

require __DIR__ . '/fcgi.php';

[, $socket, $script] = $argv;
$connection = @stream_socket_client("unix://$socket", $code, $error, 5);
if (!$connection) {
    fwrite(STDERR, "no connection: $error\n");
    exit(1);
}
stream_set_timeout($connection, 30);
fwrite($connection, fcgi_request($script));
$answer = new FcgiAnswer();
while (!$answer->ended && ($bytes = fread($connection, 65536)) !== false && $bytes !== '') {
    $answer->read($bytes);
}
echo $answer->body();
fwrite(STDERR, $answer->errors);
if ($answer->problem() !== null) {
    fwrite(STDERR, $answer->problem() . "\n");
    exit(1);
}
