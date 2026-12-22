<?php

require __DIR__ . '/expect.php';

expect('mysqli uses the native driver', 'mysqlnd', substr(mysqli_get_client_info(), 0, 7));
expect('PDO uses it too', true, in_array('mysql', PDO::getAvailableDrivers(), true));

// The way MySQL 8 checks a password needs OpenSSL inside the driver.
ob_start();
phpinfo(INFO_MODULES);
$information = ob_get_clean();
preg_match('/^Loaded plugins => (.*)$/m', $information, $plugins);
foreach (['mysql_native_password', 'caching_sha2_password', 'sha256_password'] as $plugin) {
    expect("the login $plugin", true, str_contains($plugins[1], $plugin));
}
expect('encrypted connections', 1, preg_match('/^core SSL => supported$/m', $information));
expect('compressed connections', 1, preg_match('/^Compression => supported$/m', $information));

// Nobody listens there: what matters is that both got to the network.
$refused = 2002;
try {
    new mysqli('127.0.0.1', 'nobody', '', '', 1);
    expect('mysqli finds nobody', $refused, 0);
} catch (mysqli_sql_exception $error) {
    expect('mysqli finds nobody', $refused, $error->getCode());
}
try {
    new PDO('mysql:host=127.0.0.1;port=1', 'nobody', '');
    expect('PDO finds nobody', $refused, 0);
} catch (PDOException $error) {
    expect('PDO finds nobody', $refused, $error->getCode());
}
