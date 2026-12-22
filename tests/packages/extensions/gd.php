<?php

require __DIR__ . '/expect.php';

$formats = ['png' => 'imagepng', 'jpeg' => 'imagejpeg', 'webp' => 'imagewebp', 'gif' => 'imagegif', 'bmp' => 'imagebmp', 'avif' => 'imageavif'];
foreach ($formats as $format => $write) {
    $image = imagecreatetruecolor(16, 8);
    imagefill($image, 0, 0, imagecolorallocate($image, 200, 30, 30));
    ob_start();
    $write($image);
    $bytes = ob_get_clean();
    expect("$format says what it is", "image/$format", str_replace('x-ms-', '', getimagesizefromstring($bytes)['mime']));
    $read = imagecreatefromstring($bytes);
    expect("$format keeps the size", [16, 8], [imagesx($read), imagesy($read)]);
    expect("$format keeps the color", true, (imagecolorsforindex($read, imagecolorat($read, 4, 4))['red']) > 150);
}
foreach (['FreeType Support', 'XPM Support', 'XBM Support', 'AVIF Support'] as $support) {
    expect($support, true, gd_info()[$support]);
}

expect_library('libavif');
expect_library('libaom');
