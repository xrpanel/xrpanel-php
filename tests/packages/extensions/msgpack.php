<?php

require __DIR__ . '/expect.php';

$data = ['name' => 'água', 'list' => [1, 1.5, null, true, -300]];
expect('it comes back as it was', $data, msgpack_unpack(msgpack_pack($data)));
// The format is of others too: {"a": 1}, as its authors describe it.
expect('any other language reads it', '81a16101', bin2hex(msgpack_pack(['a' => 1])));
