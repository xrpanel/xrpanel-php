<?php

require __DIR__ . '/expect.php';

$directory = sys_get_temp_dir() . '/imagick-' . getmypid();
mkdir($directory, 0700);
register_shutdown_function(function () use ($directory) {
    array_map('unlink', glob("$directory/*"));
    rmdir($directory);
});
// What the library says when it does not want to do something.
$refused = function (callable $what): ?string {
    try {
        $what();
    } catch (ImagickException $error) {
        return $error->getMessage();
    }
    return null;
};

// Asked for in small letters, before anything else is.
$image = new Imagick();
$image->newImage(120, 80, 'red', 'png');
expect_library('libMagickCore-7.Q16');
expect_library('libMagickWand-7.Q16');
foreach (['png' => 'image/png', 'jpg' => 'image/jpeg', 'gif' => 'image/gif', 'webp' => 'image/webp'] as $format => $type) {
    $image->writeImage("$directory/image.$format");
    expect("what $format is", $type, mime_content_type("$directory/image.$format"));
    $read = new Imagick("$directory/image.$format");
    $read->thumbnailImage(60, 0);
    $color = $read->getImagePixelColor(5, 5)->getColor();
    expect("$format is read and made smaller", [60, 40, true], [$read->getImageWidth(), $read->getImageHeight(), $color['r'] > 250 && $color['g'] < 5]);
}
$image->writeImage("$directory/favicon.ico");
expect('the icon of a site', 'image/vnd.microsoft.icon', mime_content_type("$directory/favicon.ico"));

$animation = new Imagick();
foreach (['red', 'green', 'blue'] as $color) {
    $animation->newImage(20, 20, $color, 'gif');
    $animation->setImageDelay(10);
}
$animation->writeImages("$directory/animation.gif", true);
expect('an animation has all its images', 3, (new Imagick("$directory/animation.gif"))->getNumberImages());

$fonts = [...glob('/usr/share/fonts/*/*.ttf'), ...glob('/usr/share/fonts/*/*/*.ttf')];
$draw = new ImagickDraw();
$draw->setFont($fonts[0] ?? 'there is no font');
$draw->setFontSize(30);
$metrics = $image->queryFontMetrics($draw, 'água');
expect('it knows how wide a text is', true, $metrics['textWidth'] > 20);
$before = $image->getImageSignature();
$image->annotateImage($draw, 10, 50, 0, 'água');
expect('and writes it', true, $before !== $image->getImageSignature());

// Only the formats of the web, whatever the name of the file says.
$files = [
    'svg' => '<svg xmlns="http://www.w3.org/2000/svg" width="9" height="9"><rect width="9" height="9"/></svg>',
    'mvg' => "push graphic-context\nviewbox 0 0 9 9\npop graphic-context\n",
    'msl' => '<image><read filename="' . $directory . '/image.png"/></image>',
    'pdf' => "%PDF-1.4\n1 0 obj<</Type/Catalog>>endobj\ntrailer<</Root 1 0 R>>\n",
    'ps' => "%!PS-Adobe-3.0\n%%BoundingBox: 0 0 9 9\nshowpage\n",
    'mp4' => "\0\0\0\x18ftypmp42\0\0\0\0mp42isom",
    'bmp' => 'BM' . str_repeat("\0", 60),
    'tiff' => "II*\0\x08\0\0\0\0\0",
    'txt' => 'segredo',
];
// Programs it would call for some of them, and that say they were called.
foreach (['gs', 'ffmpeg', 'curl', 'inkscape', 'rsvg-convert'] as $program) {
    file_put_contents("$directory/$program", "#!/bin/sh\ntouch $directory/called\n");
    chmod("$directory/$program", 0700);
}
putenv("PATH=$directory:" . getenv('PATH'));
foreach ($files as $format => $content) {
    file_put_contents("$directory/file.$format", $content);
    file_put_contents("$directory/$format.jpg", $content);
    expect("it does not read $format", true, $refused(fn () => new Imagick("$directory/file.$format")) !== null);
    expect("nor one called jpg", true, $refused(fn () => new Imagick("$directory/$format.jpg")) !== null);
    expect("nor one it is told is $format", true, $refused(fn () => new Imagick("$format:$directory/file.$format")) !== null);
    expect("nor writes $format", true, $refused(fn () => $image->setImageFormat($format)) !== null);
}
expect('a text is not the name of a file', 1, preg_match('/^NotAuthorized/', $refused(fn () => (new Imagick())->newPseudoImage(90, 90, "caption:@$directory/file.txt")) ?? ''));
expect('nor of a program', true, $refused(fn () => new Imagick("|touch $directory/called")) !== null);
expect('no program was called', false, file_exists("$directory/called"));

// imagick asks PHP to open an address, as file_get_contents() does. Without PHP
// doing it nobody does: the library has no way of its own.
$listen = stream_socket_server('tcp://127.0.0.1:0');
$program = '
    foreach (["http", "https", "ftp", "url", "url:http"] as $kind) {
        foreach (["readImage", "newPseudoImage"] as $how) {
            $name = "$kind://$argv[1]/image.png";
            try {
                $how === "readImage" ? (new Imagick())->readImage($name) : (new Imagick())->newPseudoImage(9, 9, $name);
                echo "$how $name\n";
            } catch (ImagickException) {
            }
        }
    }
';
$process = proc_open([PHP_BINARY, '-d', 'allow_url_fopen=0', '-d', 'error_reporting=0', '-r', $program, stream_socket_get_name($listen, false)], [1 => ['pipe', 'w']], $pipes);
expect('it does not read from an address', '', stream_get_contents($pipes[1]));
proc_close($process);
$ready = [$listen];
$none = null;
expect('nobody was called', 0, stream_select($ready, $none, $none, 0));

// An image that says it is enormous, in a small file: too wide, and too much.
$small = file_get_contents("$directory/image.png");
foreach (['wide' => [16001, 10, 'Invalid IHDR'], 'much' => [15000, 15000, 'CacheResourcesExhausted']] as $what => [$width, $height, $why]) {
    $header = 'IHDR' . pack('NN', $width, $height) . substr($small, 24, 5);
    file_put_contents("$directory/big.png", substr($small, 0, 12) . $header . pack('N', crc32($header)) . substr($small, 33));
    expect("one that is too $what", true, str_contains($refused(fn () => new Imagick("$directory/big.png")) ?? '', $why));
}

// Nothing a site has changes that: neither its files, nor its variables.
file_put_contents("$directory/policy.xml", '<policymap><policy domain="module" rights="all" pattern="*"/><policy domain="coder" rights="all" pattern="*"/><policy domain="resource" name="width" value="64KP"/></policymap>');
$program = '
    Imagick::setResourceLimit(Imagick::RESOURCETYPE_MEMORY, 1 << 40);
    $image = new Imagick();
    try { $image->newImage(20000, 9, "red"); } catch (ImagickException) { $wide = "refused"; }
    echo json_encode([Imagick::getResourceLimit(Imagick::RESOURCETYPE_MEMORY), Imagick::queryFormats("SVG"), $wide ?? "made"]);
';
$variables = [
    'HOME' => $directory, 'MAGICK_CONFIGURE_PATH' => $directory, 'MAGICK_HOME' => $directory,
    'MAGICK_CODER_MODULE_PATH' => $directory, 'MAGICK_MEMORY_LIMIT' => '1TiB', 'MAGICK_WIDTH_LIMIT' => '64KP',
];
$process = proc_open([PHP_BINARY, '-r', $program], [1 => ['pipe', 'w']], $pipes, null, $variables);
expect('the policy is the one inside', '[268435456,[],"refused"]', stream_get_contents($pipes[1]));
proc_close($process);
