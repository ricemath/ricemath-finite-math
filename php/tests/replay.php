<?php

declare(strict_types=1);

// Replay the data that the Java ReplayTest replays (tests/fixtures/finite.tsv and finite_f32.tsv),
// with the same tolerance: |got - expected| <= k * eps * scale, eps = 2^-52 (double) or 2^-23 (float).
require __DIR__ . '/support/check.php';

use RiceMath\FiniteMath\FiniteMath;
use RiceMath\FiniteMath\FiniteMathException;
use RiceMath\FiniteMath\When;

function num(string $t): float
{
    return match (strtolower($t)) {
        'nan' => NAN,
        'inf', '+inf', 'infinity' => INF,
        '-inf', '-infinity' => -INF,
        default => (float) $t,
    };
}

/** @return list<float> */
function numList(string $t): array
{
    return $t === '-' ? [] : array_map(num(...), explode(',', $t));
}

/**
 * Layout of the arguments of each function: f float, u unsigned int, w when, then array rules.
 *
 * @var array<string, string> $LAYOUT
 */
$LAYOUT = [
    'fv' => 'ffffw', 'pv' => 'ffffw', 'pmt' => 'ffffw', 'nper' => 'ffffw', 'rate' => 'ffffw',
    'ipmt' => 'fufffw', 'ppmt' => 'fufffw', 'simple_interest' => 'fff',
    'compound_amount' => 'fufu', 'continuous_amount' => 'fff', 'effective_rate' => 'fu',
    'nominal_rate' => 'fu', 'time_to_multiple' => 'ff', 'annuity_pv' => 'fffw',
    'annuity_fv' => 'fffw', 'growing_annuity_pv' => 'ffff', 'perpetuity' => 'ffw',
    'growing_perpetuity' => 'fff', 'sinking_fund_payment' => 'fffw', 'straight_line' => 'ffu',
    'declining_balance' => 'ffuu', 'double_declining_balance' => 'ffuu',
    'sum_of_years_digits' => 'ffuu', 'balance_after' => 'fufu', 'total_interest' => 'fuf',
    'total_paid' => 'fuf',
];
$LAYOUT['compound_amount'] = 'ffuf';

function camelName(string $snake, bool $f32): string
{
    $name = lcfirst(str_replace('_', '', ucwords($snake, '_')));
    return $f32 ? $name . 'F32' : $name;
}

/** @param list<float> $a */
function slice(array $a, int $from, int $len): array
{
    return array_slice($a, min($from, count($a)), $len);
}

function toInt(float|int $x): int
{
    return is_finite((float) $x) ? (int) $x : 0;
}

/**
 * @param list<float> $a
 * @return list<float>
 */
function dispatch(string $name, bool $f32, array $a, When $when): array
{
    global $LAYOUT;
    $m = [FiniteMath::class, camelName($name, $f32)];
    if (isset($LAYOUT[$name])) {
        $args = [];
        foreach (str_split(substr($LAYOUT[$name], 0, strlen($LAYOUT[$name]))) as $i => $kind) {
            $args[] = match ($kind) {
                'u' => toInt($a[$i]),
                'w' => $when,
                default => $a[$i],
            };
        }
        return [$m(...$args)];
    }
    $n = toInt($a[0] ?? 0);
    $nn = $n * $n;
    $result = match ($name) {
        'npv' => $m($a[0], slice($a, 1, count($a) - 1)),
        'irr' => $m($a),
        'mirr' => $m(slice($a, 2, count($a) - 2), $a[0], $a[1]),
        'add' => $m($n, toInt($a[1]), slice($a, 2, $n * toInt($a[1])), slice($a, 2 + $n * toInt($a[1]), $n * toInt($a[1]))),
        'multiply' => $m($n, toInt($a[1]), toInt($a[2]), slice($a, 3, $n * toInt($a[1])), slice($a, 3 + $n * toInt($a[1]), toInt($a[1]) * toInt($a[2]))),
        'power' => $m($n, slice($a, 2, $nn), toInt($a[1])),
        'determinant', 'stationary_distribution', 'fundamental_matrix', 'expected_steps', 'inverse'
            => $m($n, slice($a, 1, $nn)),
        'solve' => $m($n, slice($a, 1, $nn), slice($a, 1 + $nn, $n)),
        'is_row_stochastic' => $m($n, slice($a, 2, $nn), $a[1]),
        'distribution_after' => $m($n, slice($a, 2, $nn), slice($a, 2 + $nn, $n), toInt($a[1])),
        'absorption_probabilities' => $m($n, toInt($a[1]), slice($a, 2, $nn), slice($a, 2 + $nn, $n * toInt($a[1]))),
        'schedule' => (static function () use ($m, $a): array {
            $rows = $m($a[0], toInt($a[1]), $a[2]);
            $r = $rows[toInt($a[3]) - 1];
            return [$r->payment, $r->interest, $r->principal, $r->balance];
        })(),
        default => throw new LogicException("no replay for {$name}"),
    };
    if (is_bool($result)) {
        return [$result ? 1.0 : 0.0];
    }
    return is_array($result) ? array_map(floatval(...), $result) : [(float) $result];
}

function normal(string $s): string
{
    return strtolower(str_replace('_', '', $s));
}

$seen = [];
foreach ([['finite.tsv', false], ['finite_f32.tsv', true]] as [$file, $f32]) {
    $eps = $f32 ? 2 ** -23 : 2 ** -52;
    $rows = 0;
    foreach (file(repoRoot() . '/tests/fixtures/' . $file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line === '' || $line[0] === '#' || str_starts_with($line, 'function')) {
            continue;
        }
        $f = explode("\t", $line);
        [$name, $case] = $f;
        $when = $f[2] === 'begin' ? When::Begin : When::End;
        $a = numList($f[3]);
        $id = "{$file} {$name} case {$case}";
        $seen[$name] = true;
        $rows++;
        if (str_starts_with($f[4], 'err:')) {
            $tag = explode(':', $f[4]);
            try {
                dispatch($name, $f32, $a, $when);
                fail("{$id}: expected error {$tag[1]}, got a value");
            } catch (FiniteMathException $e) {
                if (normal($e->kind->name) !== normal($tag[1])) {
                    fail("{$id}: expected error {$tag[1]}, got {$e->kind->name}");
                } elseif (count($tag) > 2 && $e->field !== '' && normal($e->field) !== normal($tag[2])) {
                    fail("{$id}: expected input {$tag[2]}, got {$e->field}");
                }
            }
            continue;
        }
        $o = numList($f[4]);
        $scale = numList($f[5]);
        $k = num($f[6]);
        try {
            $y = dispatch($name, $f32, $a, $when);
        } catch (FiniteMathException $e) {
            fail("{$id}: unexpected {$e->getMessage()}");
            continue;
        }
        if (count($y) !== count($o)) {
            fail("{$id}: length " . count($y) . ' differs from ' . count($o));
            continue;
        }
        foreach ($o as $i => $want) {
            $s = count($scale) === 1 ? $scale[0] : $scale[$i];
            $err = abs($y[$i] - $want);
            if (!($err <= $k * $eps * $s)) {
                fail("{$id} element {$i}: got {$y[$i]}, expected {$want}, tolerance " . ($k * $eps * $s));
            }
        }
    }
    echo "{$file}: {$rows} rows replayed\n";
}
expect(count($seen) >= 40, 'only ' . count($seen) . ' functions were replayed');
// A function with no replay data is named here with the reason. It is not a failure.
foreach (headerNames() as $name) {
    $base = (string) preg_replace('/_f32$/', '', $name);
    if (!isset($seen[$base]) && !str_contains($base, 'propagate') && !str_starts_with($base, 'math_')) {
        $reason = 'the replay files finite.tsv and finite_f32.tsv have no row for it';
        echo "NO-REPLAY-DATA {$name}: {$reason}\n";
        $seen[$base] = true;
    }
}
finish('replay');
