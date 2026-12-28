<?php

declare(strict_types=1);

require __DIR__ . '/support/check.php';

use RiceMath\FiniteMath\ErrorKind;
use RiceMath\FiniteMath\FiniteMath;
use RiceMath\FiniteMath\FiniteMathException;
use RiceMath\FiniteMath\Library;
use RiceMath\FiniteMath\Measured;
use RiceMath\FiniteMath\Note;
use RiceMath\FiniteMath\When;

function caught(callable $call): ?FiniteMathException
{
    try {
        $call();
    } catch (FiniteMathException $e) {
        return $e;
    }
    return null;
}

$e = caught(static fn () => FiniteMath::fv(-2.0, 10.0, -100.0, 0.0, When::End));
expect($e !== null && $e->kind === ErrorKind::InvalidInput, 'fv with rate -2: invalid input');
expect($e !== null && $e->field === 'rate' && $e->position === 0, 'fv with rate -2 names the input rate');
expect($e !== null && $e->reason !== '' && str_contains($e->getMessage(), 'rate'), 'the message has the reason');

$e = caught(static fn () => FiniteMath::multiply(2, 2, 2, [1.0, 2.0], [1.0, 2.0, 3.0, 4.0]));
expect($e !== null && $e->kind === ErrorKind::LengthMismatch, 'a short array: length mismatch');
expect($e !== null && $e->expected === 4 && $e->found === 2 && $e->field === 'a', 'length error has expected and found');

$e = caught(static fn () => FiniteMath::solve(2, [1.0, 2.0, 2.0, 4.0], [1.0, 1.0]));
expect($e !== null && $e->kind === ErrorKind::Singular, 'a singular matrix: singular');

$e = caught(static fn () => FiniteMath::straightLine(1000.0, 100.0, -1));
expect($e !== null && $e->kind === ErrorKind::InvalidInput && $e->field === 'life', 'a negative uint32 is refused');

$e = caught(static fn () => FiniteMath::fvU(new Measured(0.05, -1.0), new Measured(10.0, 0.0), new Measured(-100.0, 0.0), new Measured(0.0, 0.0), When::End));
expect($e !== null && $e->kind === ErrorKind::InvalidStdDev, 'a negative std_dev: invalid std_dev');

$r = FiniteMath::fvU(new Measured(0.05, 0.01), new Measured(10.0, 0.0), new Measured(-100.0, 0.0), new Measured(0.0, 0.0), When::End);
expect($r->stdDev > 0.0 && abs($r->value - 1257.7892535548829) < 1e-9, 'a measured call gives value and std dev');
expect($r->note === 0 && Note::kind($r->note) === 0, 'the note is 0 for a plain result');
expect(Note::text(1) !== '' && Note::kind(1 + 256 * 3) === 1 && Note::position(1 + 256 * 3) === 2, 'note helpers');
expect(Library::kindName(3) === 'singular' || Library::kindName(3) !== '', 'kind name text');
expect(Library::version() !== '', 'version text');
finish('errors');
