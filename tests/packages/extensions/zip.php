<?php

require __DIR__ . '/expect.php';

$path = tempnam(sys_get_temp_dir(), 'zip');
$zip = new ZipArchive();
expect('a new file', true, $zip->open($path, ZipArchive::OVERWRITE));
$zip->addFromString('plain.txt', 'água');
$zip->addFromString('secret.txt', 'pão');
expect('a password, with a good cipher', true, $zip->setEncryptionName('secret.txt', ZipArchive::EM_AES_256, 'key'));
expect('it is written', true, $zip->close());

$zip = new ZipArchive();
expect('it is opened again', true, $zip->open($path, ZipArchive::RDONLY));
expect('what is inside', 'água', $zip->getFromName('plain.txt'));
expect('the secret stays secret', false, $zip->getFromName('secret.txt'));
$zip->setPassword('key');
expect('and comes with the password', 'pão', $zip->getFromName('secret.txt'));
$zip->close();
unlink($path);
