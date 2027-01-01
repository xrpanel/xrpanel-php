<?php

require __DIR__ . '/expect.php';

// AlmaLinux does not have a server to install. This one knows one user, and
// answers any search with the place where it was made: enough to see that the two
// sides understand each other, with TLS and without it.
const USER = 'uid=site,dc=example,dc=com';

// How LDAP writes a value: what it is, how long, and the value.
function value(int $kind, string ...$parts): string
{
    $data = implode('', $parts);
    return chr($kind) . "\x84" . pack('N', strlen($data)) . $data;
}
// One value from the start of $data, that keeps the rest.
function take(string &$data): string
{
    $size = ord($data[1]);
    $from = 2;
    if ($size > 127) {
        $from += $size - 128;
        $size = hexdec(bin2hex(substr($data, 2, $from - 2)));
    }
    $taken = substr($data, $from, $size);
    $data = substr($data, $from + $size);
    return $taken;
}
function answer(string $message): string
{
    $message = take($message);
    $id = value(2, take($message));
    $kind = ord($message[0]);
    $asked = take($message);
    $done = fn (int $kind, int $code) => value(0x30, $id, value($kind, value(10, chr($code)), value(4), value(4)));
    if ($kind === 0x60) { // Who it is: the version, the name and the password.
        take($asked);
        $good = take($asked) === USER && take($asked) === 'água';
        return $done(0x61, $good ? 0 : 49);
    }
    if ($kind === 0x63) { // A search.
        $attribute = value(0x30, value(4, 'cn'), value(0x31, value(4, 'Água')));
        return value(0x30, $id, value(0x64, value(4, take($asked)), value(0x30, $attribute))) . $done(0x65, 0);
    }
    return '';
}

$directory = sys_get_temp_dir() . '/ldap-' . getmypid();
mkdir($directory, 0700);
// A certificate for the address, and not for a name: the library changes
// localhost into the name of the machine.
file_put_contents("$directory/openssl.cnf", "[req]\ndistinguished_name = name\n[name]\n[here]\nsubjectAltName = IP:127.0.0.1\n");
$secure = function (string $name) use ($directory) {
    $how = ['config' => "$directory/openssl.cnf", 'digest_alg' => 'sha256', 'x509_extensions' => 'here', 'private_key_bits' => 2048];
    $key = openssl_pkey_new($how);
    $request = openssl_csr_new(['commonName' => $name], $key, $how);
    openssl_x509_export(openssl_csr_sign($request, null, $key, 1, $how), $certificate);
    openssl_pkey_export($key, $private, null, $how);
    file_put_contents("$directory/$name.crt", $certificate);
    file_put_contents("$directory/$name.pem", $certificate . $private);
    $context = stream_context_create(['ssl' => ['local_cert' => "$directory/$name.pem"]]);
    return stream_socket_server('tls://127.0.0.1:0', context: $context);
};
$plain = stream_socket_server('tcp://127.0.0.1:0');
$known = $secure('known');
$stranger = $secure('stranger');
$port = fn ($socket) => parse_url('tcp://' . stream_socket_get_name($socket, false), PHP_URL_PORT);

$parent = getmypid();
$child = pcntl_fork();
if ($child === 0) {
    while (posix_getppid() === $parent) {
        $ready = [$plain, $known, $stranger];
        $none = null;
        if (!stream_select($ready, $none, $none, 1)) {
            continue;
        }
        // One at a time. A client that does not trust it leaves: no matter.
        $connection = @stream_socket_accept(reset($ready), 5);
        while ($connection && ($message = fread($connection, 8192))) {
            fwrite($connection, answer($message));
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

$connect = function (string $address) {
    $ldap = ldap_connect($address);
    ldap_set_option($ldap, LDAP_OPT_PROTOCOL_VERSION, 3);
    ldap_set_option($ldap, LDAP_OPT_NETWORK_TIMEOUT, 5);
    return $ldap;
};
$ldap = $connect("ldap://127.0.0.1:{$port($plain)}");
expect('a wrong password does not go in', [false, 49], [@ldap_bind($ldap, USER, 'outra'), ldap_errno($ldap)]);
expect('the right one does', true, ldap_bind($ldap, USER, 'água'));
$found = ldap_get_entries($ldap, ldap_search($ldap, 'dc=example,dc=com', '(uid=site)', ['cn']));
expect('it finds someone', ['dc=example,dc=com', 'Água'], [$found[0]['dn'], $found[0]['cn'][0]]);
ldap_unbind($ldap);

// The library reads this once, before the first connection with TLS.
ldap_set_option(null, LDAP_OPT_X_TLS_CACERTFILE, "$directory/known.crt");
expect('with TLS, it trusts who it was told to', true, ldap_bind($connect("ldaps://127.0.0.1:{$port($known)}"), USER, 'água'));
expect('and nobody else', false, @ldap_bind($connect("ldaps://127.0.0.1:{$port($stranger)}"), USER, 'água'));
expect('what goes into a search is not part of it', 'a\2ab\28', ldap_escape('a*b(', '', LDAP_ESCAPE_FILTER));
