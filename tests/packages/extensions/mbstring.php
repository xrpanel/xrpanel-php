<?php

require __DIR__ . '/expect.php';

expect('letters, and not bytes', 4, mb_strlen('ação'));
expect('capitals with accents', 'AÇÃO', mb_strtoupper('ação'));
expect('another encoding', '61e7e36f', bin2hex(mb_convert_encoding('ação', 'ISO-8859-1', 'UTF-8')));
// It works in every line. From 8.6 on it also says it is deprecated, and that is
// silenced here, and only here.
set_error_handler(null);
error_reporting(E_ALL & ~E_DEPRECATED);
expect('regular expressions', true, mb_ereg('^aç', 'ação'));
