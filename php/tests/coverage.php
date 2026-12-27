<?php

declare(strict_types=1);

// Each C function needs a call in the wrapper, or a line in php/not-in-this-package.tsv.
require __DIR__ . '/support/check.php';

/**
 * @param list<string> $names
 * @param array<string, string> $excluded
 * @return list<string>
 */
function missingNames(array $names, string $source, array $excluded): array
{
    $missing = [];
    foreach ($names as $name) {
        if (!str_contains($source, 'rm_finite_' . $name . '(') && !isset($excluded[$name])) {
            $missing[] = $name;
        }
    }
    return $missing;
}

$source = '';
foreach (glob(dirname(__DIR__) . '/src/*.php') ?: [] as $file) {
    $source .= file_get_contents($file);
}
$excluded = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    $parts = explode("\t", $line);
    if (count($parts) !== 2 || trim($parts[1]) === '') {
        fail("not-in-this-package.tsv: a line needs a function, a tab and a reason: {$line}");
        continue;
    }
    $excluded[$parts[0]] = $parts[1];
}
$names = headerNames();
expect($names !== [], 'the headers have no function names');
foreach (missingNames($names, $source, $excluded) as $name) {
    fail("function {$name} has no call in the wrapper and no line in not-in-this-package.tsv");
}
foreach (array_keys($excluded) as $name) {
    expect(in_array($name, $names, true), "not-in-this-package.tsv names {$name}, which is not in the headers");
    expect(!str_contains($source, 'rm_finite_' . $name . '('), "{$name} has a call and a line in the tsv");
}
// The check must fail for a function that nobody wrapped.
$probe = missingNames([...$names, 'probe_new_function'], $source, $excluded);
expect($probe === ['probe_new_function'], 'the coverage check did not name a new function');
echo count($names) > 0 ? "coverage: checked every function of the headers\n" : '';
finish('coverage');
