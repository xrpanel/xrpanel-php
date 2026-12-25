<?php

// The little of FastCGI the tests need: one request for a script, and the
// answer, which may come in pieces.

const FCGI_BEGIN = 1, FCGI_END = 3, FCGI_PARAMS = 4, FCGI_STDIN = 5, FCGI_STDOUT = 6, FCGI_STDERR = 7;

function fcgi_record(int $type, string $content): string
{
    return pack('CCnnCx', 1, $type, 1, strlen($content), 0) . $content;
}

function fcgi_text(string $text): string
{
    $length = strlen($text);
    return $length < 128 ? chr($length) : pack('N', $length | 0x80000000);
}

function fcgi_request(string $script): string
{
    $params = '';
    foreach (['REQUEST_METHOD' => 'GET', 'SCRIPT_FILENAME' => $script, 'SCRIPT_NAME' => '/' . basename($script),
        'DOCUMENT_ROOT' => dirname($script), 'SERVER_PROTOCOL' => 'HTTP/1.1'] as $name => $value) {
        $params .= fcgi_text($name) . fcgi_text($value) . $name . $value;
    }
    return fcgi_record(FCGI_BEGIN, pack('nCx5', 1, 0)) . fcgi_record(FCGI_PARAMS, $params)
        . fcgi_record(FCGI_PARAMS, '') . fcgi_record(FCGI_STDIN, '');
}

final class FcgiAnswer
{
    /** Whether the FPM said that it is the end. */
    public bool $ended = false;
    public string $errors = '';
    private string $output = '';
    private string $waiting = '';

    public function read(string $bytes): void
    {
        $this->waiting .= $bytes;
        while (strlen($this->waiting) >= 8) {
            ['type' => $type, 'length' => $length, 'padding' => $padding]
                = unpack('Cversion/Ctype/nid/nlength/Cpadding', $this->waiting);
            if (strlen($this->waiting) < 8 + $length + $padding) {
                return;
            }
            $content = substr($this->waiting, 8, $length);
            $this->waiting = substr($this->waiting, 8 + $length + $padding);
            match ($type) {
                FCGI_STDOUT => $this->output .= $content,
                FCGI_STDERR => $this->errors .= "$content\n",
                FCGI_END => $this->ended = true,
                default => null,
            };
        }
    }

    public function body(): string
    {
        return explode("\r\n\r\n", $this->output, 2)[1] ?? '';
    }

    /** Why it is not a good answer, or null if it is. */
    public function problem(): ?string
    {
        if (!$this->ended) {
            return 'the answer stopped halfway';
        }
        $headers = explode("\r\n\r\n", $this->output, 2)[0];
        return preg_match('/^Status: (?!200)(.*)$/m', $headers, $status) ? 'status ' . trim($status[1]) : null;
    }
}
