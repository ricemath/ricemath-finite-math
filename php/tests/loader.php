<?php

declare(strict_types=1);

require __DIR__ . '/support/check.php';

use RiceMath\FiniteMath\FiniteMathException;
use RiceMath\FiniteMath\Library;

$good = getenv(Library::ENV);
expect(is_string($good) && is_file($good), 'RICEMATH_FINITE_MATH_LIB must name the built library for this test');

// 1. The variable wins when it is right.
$ffi = Library::load($good, '/nonexistent-folder');
expect($ffi->rm_finite_version() !== '', 'load with the variable');

// 2. A wrong variable and no library in the folder: the error names each place.
$bad = sys_get_temp_dir() . '/no-such-ricemath-library.so';
try {
    Library::load($bad, '/nonexistent-folder');
    // The system search may find a library; then only the order is proved by case 1.
} catch (FiniteMathException $e) {
    $text = $e->getMessage();
    expect(str_contains($text, Library::ENV . '=' . $bad), 'the error names the variable and its path');
    expect(str_contains($text, '/nonexistent-folder'), 'the error names the folder');
    expect(str_contains($text, 'system search'), 'the error names the system search');
}

// 3. A wrong variable falls through to the folder.
$dir = sys_get_temp_dir() . '/ricemath-loader-' . getmypid();
mkdir($dir);
copy($good, $dir . '/' . Library::fileName());
$ffi = Library::load($bad, $dir);
expect($ffi->rm_finite_version() !== '', 'load from the folder after a wrong variable');
unlink($dir . '/' . Library::fileName());
rmdir($dir);
finish('loader');
