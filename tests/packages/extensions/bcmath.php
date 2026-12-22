<?php

require __DIR__ . '/expect.php';

expect('a sum without the errors of floating point', '0.3', bcadd('0.1', '0.2', 1));
expect('a number longer than any integer', '1606938044258990275541962092341162602522202993782792835301376', bcpow('2', '200'));
