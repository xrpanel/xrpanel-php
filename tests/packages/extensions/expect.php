<?php

// What the tests of the extensions share. They say nothing when all is well.

error_reporting(E_ALL);
set_error_handler(function (int $level, string $message, string $file, int $line): bool {
    // One that the test expects, and keeps quiet with @.
    if ((error_reporting() & $level) === 0) {
        return true;
    }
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

/** The library in use is ours, and not one the system happens to have. */
function expect_library(string $name): void
{
    preg_match_all("#\\S*/$name\\.so\\S*#", file_get_contents('/proc/self/maps'), $found);
    expect("where $name comes from", ['/opt/xrpanel/php/lib'], array_values(array_unique(array_map('dirname', $found[0]))));
}
