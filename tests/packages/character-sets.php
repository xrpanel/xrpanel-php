<?php

// The character sets of old sites and files. Without a word when all is well.

$sets = ['ISO-8859-2', 'Windows-1251', 'Windows-1257', 'CP850', 'GBK', 'BIG5', 'EUC-KR', 'EUC-JP', 'SJIS', 'ISO-2022-JP'];
foreach ($sets as $set) {
    if (@iconv('UTF-8', $set, 'ok') !== 'ok') {
        fwrite(STDERR, "$set is missing\n");
    }
}
