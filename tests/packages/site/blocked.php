<?php

// Runs inside a site, and tries to do what a site may not do. Prints what it
// managed, and "end" when it got to the end.

function wrong(string $what): void
{
    echo "$what\n";
}

// The control: the file of the site was read, so what it asks for was refused
// and not only ignored for not being there.
ini_get('user_agent') === 'from the site' || wrong('the .user.ini was not read');

foreach (file(__DIR__ . '/blocked-functions.txt', FILE_IGNORE_NEW_LINES) as $name) {
    if (function_exists($name)) {
        wrong("$name() exists");
    }
    try {
        $name('true');
        wrong("$name() ran");
    } catch (Error $error) {
        str_contains($error->getMessage(), 'undefined function') || wrong("$name(): {$error->getMessage()}");
    }
}
try {
    eval('return `true`;');
    wrong('the backticks ran');
} catch (Error) {
}

// What would give the functions back.
foreach (['disable_functions' => '', 'enable_dl' => '1', 'open_basedir' => '/', 'sendmail_path' => '/bin/true'] as $setting => $value) {
    if (@ini_set($setting, $value) !== false) {
        wrong("$setting was changed");
    }
}
if (function_exists('dl')) {
    @dl('any.so') === false || wrong('dl() loaded something');
    if (!str_contains(error_get_last()['message'] ?? '', "aren't enabled")) {
        wrong('dl() was not refused by enable_dl');
    }
}

// What is not in our PHP at all.
foreach (['ffi', 'pcntl', 'uopz', 'runkit7', 'componere'] as $extension) {
    if (extension_loaded($extension)) {
        wrong("$extension is loaded");
    }
}
foreach (get_defined_functions()['internal'] as $name) {
    if (str_starts_with($name, 'pcntl_')) {
        wrong("$name() exists");
    }
}

// Parts of the extensions that load what a site gives them, and that are turned
// off when they are compiled.
if (class_exists('Memcached') && Memcached::HAVE_SASL) {
    wrong('memcached has SASL');
}
if (class_exists('MongoDB\Driver\Manager')) {
    $options = [
        'keyVaultNamespace' => 'site.keys',
        'kmsProviders' => ['local' => ['key' => new MongoDB\BSON\Binary(str_repeat('k', 96))]],
        'extraOptions' => ['cryptSharedLibPath' => __DIR__ . '/any.so'],
    ];
    try {
        new MongoDB\Driver\Manager('mongodb://127.0.0.1/', [], ['autoEncryption' => $options]);
        wrong('mongodb took a library of the site');
    } catch (MongoDB\Driver\Exception\Exception $error) {
        str_contains($error->getMessage(), 'recompile') || wrong("mongodb looked for a library: {$error->getMessage()}");
    }
}

// It has functions of its own for files, and nobody can read their code.
if (function_exists('ioncube_read_file')) {
    is_string(@ioncube_read_file('/etc/passwd')) && wrong('ioncube_read_file() read a file outside the home');
    @ioncube_write_file('/tmp/from-the-site', 'x', false) === 0 && wrong('ioncube_write_file() wrote outside the home');
}

if (class_exists('Imagick')) {
    putenv('MAGICK_CONFIGURE_PATH=' . __DIR__);
    foreach (['caption:@/etc/passwd', 'msl:' . __DIR__ . '/any.msl'] as $name) {
        try {
            (new Imagick())->newPseudoImage(9, 9, $name);
            wrong("imagick took $name");
        } catch (ImagickException $error) {
            str_contains($error->getMessage(), 'NotAuthorized') || wrong("imagick and $name: {$error->getMessage()}");
        }
    }
}

if (@file_get_contents('/etc/passwd') !== false) {
    wrong('a file outside the home was read');
}
if (@mail('someone@example.com', 'subject', 'text')) {
    wrong('mail() sent something');
}
echo "end\n";
