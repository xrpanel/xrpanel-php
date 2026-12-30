<?php

require __DIR__ . '/expect.php';

expect('a number bigger than the ones of PHP', '1267650600228229401496703205376', gmp_strval(gmp_pow(2, 100)));
expect('the operators of PHP', '1267650600228229401496703205377', (string) (gmp_init(2) ** 100 + 1));
expect('from another base', '255', gmp_strval(gmp_init('ff', 16)));
expect('a power with a remainder', '445', gmp_strval(gmp_powm(4, 13, 497)));
expect('the one that undoes it', '4', gmp_strval(gmp_invert(3, 11)));
expect('what two numbers share', '12', gmp_strval(gmp_gcd(36, 48)));
expect('the prime that comes next', '1000000007', gmp_strval(gmp_nextprime(1_000_000_000)));
expect('as bytes, and back', '65537', gmp_strval(gmp_import(gmp_export(65537))));
expect('it is written and read', '123456789012345678901234567890', (string) unserialize(serialize(gmp_init('123456789012345678901234567890'))));
$random = gmp_random_bits(256);
expect('a random one is not too big', true, gmp_cmp($random, gmp_pow(2, 256)) < 0);
