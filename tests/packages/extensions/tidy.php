<?php

require __DIR__ . '/expect.php';

$options = ['show-body-only' => true, 'wrap' => 0, 'indent' => false];
$repaired = tidy_repair_string('<p>Início <b>em <i>negrito</b></i><p>outro', $options, 'utf8');
expect('it closes what is open, in the right order', "<p>Início <b>em <i>negrito</i></b></p>\n<p>outro</p>", trim($repaired));
expect_library('libtidy');

$tidy = new tidy();
$tidy->parseString('<!DOCTYPE html><html lang="pt"><head><title>Página</title></head><body><nav>x</nav><nave>z</nave><p>y</body></html>', ['wrap' => 70], 'utf8');
preg_match_all('/^line 1 column \d+ - Error: <(\w+)> is not recognized/m', (string) $tidy->errorBuffer, $wrong);
expect('it knows HTML 5, and says what is not', ['nave'], $wrong[1]);
expect('the parts of the page', 'Página', trim($tidy->html()->child[0]->child[0]->child[0]->value));
expect('its options', 70, $tidy->getOpt('wrap'));

$xml = tidy_repair_string('<a><b>1</b></a>', ['input-xml' => true, 'output-xml' => true, 'wrap' => 0], 'utf8');
expect('XML', '<a><b>1</b></a>', preg_replace('/\s+/', '', $xml));
