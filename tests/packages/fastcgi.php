<?php

// Asks an FPM for a script, as a web server does, and prints the answer.
//
//   php fastcgi.php SOCKET SCRIPT
//
// Ends with an error if the FPM does not answer with 200.

const BEGIN = 1, END = 3, PARAMS = 4, STDIN_ = 5, STDOUT_ = 6, STDERR_ = 7;

function fail(string $why): never
{
    fwrite(STDERR, "$why\n");
    exit(1);
}

function record(int $type, string $content): string
{
    return pack('CCnnCx', 1, $type, 1, strlen($content), 0) . $content;
}

function text(string $text): string
{
    $length = strlen($text);
    return $length < 128 ? chr($length) : pack('N', $length | 0x80000000);
}

[, $socket, $script] = $argv;
$connection = @stream_socket_client("unix://$socket", $code, $error, 5) ?: fail("no connection: $error");
stream_set_timeout($connection, 30);

$params = '';
foreach (['REQUEST_METHOD' => 'GET', 'SCRIPT_FILENAME' => $script, 'SCRIPT_NAME' => '/' . basename($script),
    'DOCUMENT_ROOT' => dirname($script), 'SERVER_PROTOCOL' => 'HTTP/1.1'] as $name => $value) {
    $params .= text($name) . text($value) . $name . $value;
}
fwrite($connection, record(BEGIN, pack('nCx5', 1, 0)) . record(PARAMS, $params) . record(PARAMS, '') . record(STDIN_, ''));

$answer = '';
do {
    $header = stream_get_contents($connection, 8);
    strlen($header) === 8 || fail('the answer stopped halfway');
    ['type' => $type, 'length' => $length, 'padding' => $padding] = unpack('Cversion/Ctype/nid/nlength/Cpadding', $header);
    $content = $length + $padding > 0 ? substr(stream_get_contents($connection, $length + $padding), 0, $length) : '';
    match ($type) {
        STDOUT_ => $answer .= $content,
        STDERR_ => fwrite(STDERR, "$content\n"),
        default => null,
    };
} while ($type !== END);

[$headers, $body] = explode("\r\n\r\n", $answer, 2) + [1 => ''];
echo $body;
if (preg_match('/^Status: (?!200)(.*)$/m', $headers, $status)) {
    fail("status $status[1]");
}
