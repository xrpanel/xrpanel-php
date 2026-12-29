<?php

require __DIR__ . '/expect.php';

$data = ['name' => 'água', 'list' => array_fill(0, 50, ['a page', 1.5, null, true]), 'when' => new DateTimeImmutable('2026-12-25')];
$written = igbinary_serialize($data);
expect('it comes back as it was', serialize($data), serialize(igbinary_unserialize($written)));
expect('it is smaller', true, strlen($written) < strlen(serialize($data)) / 2);

ini_set('session.serialize_handler', 'igbinary');
expect('sessions can use it', 'igbinary', ini_get('session.serialize_handler'));
