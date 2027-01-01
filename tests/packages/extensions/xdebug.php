<?php

require __DIR__ . '/expect.php';

// Each mode is chosen when PHP starts, so each one is another PHP.
$run = function (array $options, string $program): string {
    $command = [PHP_BINARY];
    foreach (['opcache.enable_cli' => 0, 'html_errors' => 0] + $options as $name => $value) {
        array_push($command, '-d', "$name=$value");
    }
    $process = proc_open([...$command, '-r', $program], [1 => ['pipe', 'w'], 2 => ['redirect', 1]], $pipes);
    $output = stream_get_contents($pipes[1]);
    proc_close($process);
    return $output;
};

expect('who installs it wants it on', 'develop', $run([], 'echo implode(",", xdebug_info("mode"));'));
expect('it is off when asked', '', $run(['xdebug.mode' => 'off'], 'echo implode(",", xdebug_info("mode"));'));
expect('it shows a value with its type', true, str_contains($run([], 'var_dump(["a" => 1.5]);'), 'double(1.5)'));

$covered = $run(['xdebug.mode' => 'coverage'], '
    file_put_contents($file = tempnam(sys_get_temp_dir(), "covered"), "<?php\n\$a = 1;\nif (\$a > 1) {\n    \$a = 2;\n}\n");
    xdebug_start_code_coverage(XDEBUG_CC_UNUSED);
    include $file;
    echo json_encode(xdebug_get_code_coverage()[$file]);
    unlink($file);
');
expect('it knows which lines ran', [1, -1], [json_decode($covered, true)[2] ?? $covered, json_decode($covered, true)[4] ?? $covered]);

$directory = sys_get_temp_dir() . '/xdebug-' . getmypid();
mkdir($directory, 0700);
$run(['xdebug.mode' => 'profile', 'xdebug.start_with_request' => 'yes', 'xdebug.output_dir' => $directory], 'strrev("a");');
$files = glob("$directory/cachegrind.out.*.gz");
expect('it measures a program, and packs what it writes', 1, count($files));
expect('what it measured', true, str_contains(file_get_contents("compress.zlib://$files[0]"), 'php::strrev'));
array_map('unlink', $files);
rmdir($directory);

// An editor waits for it, and it calls: here, this one is the editor.
$editor = stream_socket_server('tcp://127.0.0.1:0');
$port = parse_url('tcp://' . stream_socket_get_name($editor, false), PHP_URL_PORT);
$program = proc_open(
    [PHP_BINARY, '-d', 'opcache.enable_cli=0', '-d', 'xdebug.mode=debug', '-d', 'xdebug.start_with_request=yes', '-d', 'xdebug.client_host=127.0.0.1', '-d', "xdebug.client_port=$port", '-r', 'echo "ran";'],
    [1 => ['pipe', 'w'], 2 => ['redirect', 1]],
    $pipes,
);
$call = stream_socket_accept($editor, 10);
$hello = '';
while (!str_contains($hello, '</init>') && ($part = fread($call, 4096))) {
    $hello .= $part;
}
expect('it calls the editor', true, str_contains($hello, 'urn:debugger_protocol_v1'));
fwrite($call, "detach -i 1\0");
expect('the editor lets it go on', 'ran', stream_get_contents($pipes[1]));
fclose($call);
proc_close($program);
