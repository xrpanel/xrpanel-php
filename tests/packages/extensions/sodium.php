<?php

require __DIR__ . '/expect.php';

$nonce = str_repeat('n', SODIUM_CRYPTO_SECRETBOX_NONCEBYTES);
$key = str_repeat('k', SODIUM_CRYPTO_SECRETBOX_KEYBYTES);
$box = sodium_crypto_secretbox('água', $nonce, $key);
expect('what was hidden comes back', 'água', sodium_crypto_secretbox_open($box, $nonce, $key));
expect('what was changed does not', false, sodium_crypto_secretbox_open(strrev($box), $nonce, $key));

$keys = sodium_crypto_sign_keypair();
$signature = sodium_crypto_sign_detached('água', sodium_crypto_sign_secretkey($keys));
expect('a signature', true, sodium_crypto_sign_verify_detached($signature, 'água', sodium_crypto_sign_publickey($keys)));

$hash = sodium_crypto_pwhash_str('password', SODIUM_CRYPTO_PWHASH_OPSLIMIT_INTERACTIVE, SODIUM_CRYPTO_PWHASH_MEMLIMIT_INTERACTIVE);
expect('a password', true, sodium_crypto_pwhash_str_verify($hash, 'password'));

expect_library('libsodium');
