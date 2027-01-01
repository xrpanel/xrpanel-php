<?php

require __DIR__ . '/expect.php';

$number = new NumberFormatter('pt_BR', NumberFormatter::DECIMAL);
expect('a number as Brazil writes it', '1.234,5', $number->format(1234.5));
expect('a domain name with accents', 'xn--ao-siap.com.br', idn_to_ascii('ação.com.br'));
$names = ['zebra', 'água', 'casa'];
(new Collator('pt_BR'))->sort($names);
expect('the order of a dictionary', ['água', 'casa', 'zebra'], $names);
expect('one letter with its accent', "\u{e7}", Normalizer::normalize("c\u{327}", Normalizer::FORM_C));
