<?php

require __DIR__ . '/expect.php';

expect('letters, and not bytes', 4, mb_strlen('ação'));
expect('capitals with accents', 'AÇÃO', mb_strtoupper('ação'));
expect('another encoding', '61e7e36f', bin2hex(mb_convert_encoding('ação', 'ISO-8859-1', 'UTF-8')));
expect('regular expressions', true, mb_ereg('^aç', 'ação'));
