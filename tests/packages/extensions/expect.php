<?php

// What the tests of the extensions share. They say nothing when all is well.

error_reporting(E_ALL);
set_error_handler(function (int $level, string $message, string $file, int $line): never {
    fwrite(STDERR, "$message, in line $line\n");
    exit(1);
});

function expect(string $what, mixed $expected, mixed $found): void
{
    if ($expected !== $found) {
        fwrite(STDERR, "$what\nexpected: " . var_export($expected, true) . "\nfound:    " . var_export($found, true) . "\n");
        exit(1);
    }
}
