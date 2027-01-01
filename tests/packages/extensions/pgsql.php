<?php

require __DIR__ . '/expect.php';

// A server only for this, in a directory of its own, and without the network. It
// does not start as root: it runs as the user its package makes.
$programs = file_exists('/usr/bin/initdb') ? '/usr/bin' : max(glob('/usr/lib/postgresql/*/bin'));
$user = posix_getpwnam('postgres');
$directory = sys_get_temp_dir() . '/pgsql-' . getmypid();
mkdir($directory, 0700);
file_put_contents("$directory/password", 'água');
file_put_contents("$directory/log", '');
foreach ([$directory, "$directory/password", "$directory/log"] as $path) {
    chown($path, $user['uid']);
}
$start = function (string $program, array $arguments) use ($programs, $user, $directory): int {
    $child = pcntl_fork();
    if ($child === 0) {
        posix_setgid($user['gid']);
        posix_setuid($user['uid']);
        chdir($directory);
        fclose(STDOUT);
        fclose(STDERR);
        // The first two that are open again are the output and the errors.
        $output = fopen("$directory/log", 'a');
        $errors = fopen("$directory/log", 'a');
        pcntl_exec("$programs/$program", $arguments, ['LC_ALL' => 'C', 'PATH' => $programs]);
        posix_kill(getmypid(), SIGKILL);
    }
    return $child;
};
$made = $start('initdb', ['-D', "$directory/data", '-U', 'site', '-A', 'scram-sha-256', "--pwfile=$directory/password", '-E', 'UTF8', '--no-sync']);
pcntl_waitpid($made, $status);
expect('the server is made', 0, pcntl_wexitstatus($status));
$server = $start('postgres', ['-D', "$directory/data", '-k', $directory, '-c', 'listen_addresses=', '-c', 'fsync=off']);
register_shutdown_function(function () use ($server, $directory) {
    posix_kill($server, SIGINT);
    pcntl_waitpid($server, $status);
    $files = new RecursiveIteratorIterator(
        new RecursiveDirectoryIterator($directory, FilesystemIterator::SKIP_DOTS),
        RecursiveIteratorIterator::CHILD_FIRST,
    );
    foreach ($files as $file) {
        $file->isDir() && !$file->isLink() ? rmdir((string) $file) : unlink((string) $file);
    }
    rmdir($directory);
});

$address = "host=$directory dbname=postgres user=site";
$connection = false;
for ($i = 0; $i < 100 && !$connection; $i++) {
    usleep(100_000);
    $connection = @pg_connect("$address password=água");
}
expect('it goes in with a password', true, $connection !== false);
expect('and not with another one', false, @pg_connect("$address password=outra"));

pg_query($connection, 'CREATE TABLE pages (id serial PRIMARY KEY, title text, body bytea, shown boolean)');
$row = pg_query_params($connection, 'INSERT INTO pages (title, shown) VALUES ($1, $2) RETURNING id, title', ['água', 'true']);
expect('it writes and reads', ['id' => '1', 'title' => 'água'], pg_fetch_assoc($row));
expect('many lines at once', true, pg_copy_from($connection, 'pages (title)', ["um\n", "dois\n"]));
expect('they are there', ['água', 'um', 'dois'], pg_fetch_all_columns(pg_query($connection, 'SELECT title FROM pages ORDER BY id')));
expect('a quote does not end the text', "'d''água'", pg_escape_literal($connection, "d'água"));

$pdo = new PDO("pgsql:host=$directory;dbname=postgres", 'site', 'água', [PDO::ATTR_EMULATE_PREPARES => false]);
$pdo->beginTransaction();
$insert = $pdo->prepare('INSERT INTO pages (title, body, shown) VALUES (:title, :body, :shown)');
$insert->bindValue('title', 'três');
$insert->bindValue('body', "\0\xff", PDO::PARAM_LOB);
$insert->bindValue('shown', false, PDO::PARAM_BOOL);
$insert->execute();
$pdo->commit();
$found = $pdo->query("SELECT id, body, shown FROM pages WHERE title = 'três'")->fetch(PDO::FETCH_ASSOC);
expect('PDO gives each type', [4, "\0\xff", false], [$found['id'], stream_get_contents($found['body']), $found['shown']]);
$code = null;
try {
    $pdo->query('SELECT nothing FROM pages');
} catch (PDOException $error) {
    $code = $error->getCode();
}
expect('PDO says what the server did not like', '42703', $code);
