<?php

require __DIR__ . '/expect.php';

$pdo = new PDO('sqlite::memory:');
$pdo->exec('CREATE TABLE names (name TEXT)');
$pdo->prepare('INSERT INTO names VALUES (?)')->execute(["d'água"]);
expect('PDO gets back what it stored', "d'água", $pdo->query('SELECT name FROM names')->fetchColumn());

$sqlite = new SQLite3(':memory:');
expect('SQLite answers without PDO', 42, $sqlite->querySingle('SELECT 6 * 7'));
