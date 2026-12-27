<?php

declare(strict_types=1);

// Small helpers for the plain test programs. A failure sets the exit code to 1.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $msg, string $file, int $line): bool {
    throw new ErrorException($msg, 0, $no, $file, $line);
});
require_once dirname(__DIR__, 2) . '/src/autoload.php';

/** @var list<string> $GLOBALS['failures'] */
$GLOBALS['failures'] = [];

function fail(string $message): void
{
    $GLOBALS['failures'][] = $message;
}

function expect(bool $ok, string $message): void
{
    if (!$ok) {
        fail($message);
    }
}

function finish(string $name): never
{
    $failures = $GLOBALS['failures'];
    foreach (array_slice($failures, 0, 30) as $line) {
        echo $line, "\n";
    }
    if ($failures !== []) {
        echo $name, ': ', count($failures), " failures\n";
        exit(1);
    }
    echo $name, " ok\n";
    exit(0);
}

function repoRoot(): string
{
    return dirname(__DIR__, 3);
}

/** @return list<string> the C function names (without the rm_finite_ prefix) in the headers */
function headerNames(?string $dir = null): array
{
    $dir ??= repoRoot() . '/capi/include';
    $names = [];
    foreach (glob($dir . '/ricemath_finite_math*.h') ?: [] as $file) {
        $text = (string) preg_replace('~/\*.*?\*/~s', '', (string) file_get_contents($file));
        preg_match_all('/\brm_finite_(\w+)\s*\(/', $text, $m);
        foreach ($m[1] as $name) {
            $names[$name] = true;
        }
    }
    return array_keys($names);
}
