<?php

require __DIR__ . '/expect.php';

/** Talks to a server in the same program, instead of the network. */
class LocalClient extends SoapClient
{
    public SoapServer $server;

    public function __doRequest(string $request, string $location, string $action, int $version, bool $oneWay = false, mixed ...$rest): ?string
    {
        ob_start();
        $this->server->handle($request);
        return ob_get_clean();
    }
}

class Service
{
    public function double(int $number): int
    {
        return $number * 2;
    }
}

$options = ['uri' => 'urn:test', 'location' => 'http://localhost/'];
$client = new LocalClient(null, $options);
$client->server = new SoapServer(null, $options);
$client->server->setClass(Service::class);
expect('a question and its answer', 42, $client->double(21));
