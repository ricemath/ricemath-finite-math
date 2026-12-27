<?php

declare(strict_types=1);

// Run the example of php/README.md and compare its output with the output on the page.
// Check that the page has no "in preparation" line and names every call.
require __DIR__ . '/support/check.php';

$page = (string) file_get_contents(repoRoot() . '/php/README.md');
expect(!str_contains($page, '<!-- package: in preparation -->'), 'the page still has the in-preparation line');
expect(str_contains($page, '## Release notes'), 'the page has no Release notes section');

$ok = preg_match('/## A complete example.*?```php\n(.*?)```.*?```text\n(.*?)```/s', $page, $m) === 1;
expect($ok, 'the page has no example with its output');
if ($ok) {
    $dir = repoRoot() . '/target/php';
    is_dir($dir) || mkdir($dir, 0777, true);
    $code = str_replace(
        "require __DIR__ . '/vendor/autoload.php';",
        "require '" . repoRoot() . "/php/src/autoload.php';",
        $m[1],
    );
    expect($code !== $m[1], 'the example does not load the package with vendor/autoload.php');
    file_put_contents($dir . '/example.php', $code);
    $cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 ' . escapeshellarg($dir . '/example.php') . ' 2>&1';
    $got = (string) shell_exec($cmd);
    expect($got === $m[2], "the example prints:\n{$got}but the page shows:\n{$m[2]}");
}

// Each wrapper method appears on the page.
$source = (string) file_get_contents(repoRoot() . '/php/src/FiniteMath.php');
preg_match_all('/public static function (\w+)\(/', $source, $methods);
foreach ($methods[1] as $method) {
    expect(str_contains($page, "`FiniteMath::{$method}`"), "the page does not name FiniteMath::{$method}");
}
// Each function of the headers is on the page by its C name group, or is named in the tsv.
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    expect(str_contains($page, '`' . explode("\t", $line)[0] . '`'), 'the page does not name ' . explode("\t", $line)[0]);
}
finish('page');
