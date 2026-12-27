<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\FiniteMath\FiniteMath;
use RiceMath\FiniteMath\FiniteMathException;
use RiceMath\FiniteMath\Measured;
use RiceMath\FiniteMath\When;

$fv = FiniteMath::fv(0.05, 10.0, -100.0, 0.0, When::End);
printf("future value: %.2f\n", $fv);

$schedule = FiniteMath::schedule(0.01, 3, 1000.0);
printf("first payment: %.2f, balance after it: %.2f\n", $schedule[0]->payment, $schedule[0]->balance);

$measured = FiniteMath::fvU(
    new Measured(0.05, 0.01),
    new Measured(10.0, 0.0),
    new Measured(-100.0, 0.0),
    new Measured(0.0, 0.0),
    When::End,
);
printf("future value: %.2f, standard deviation %.2f, note %d\n", $measured->value, $measured->stdDev, $measured->note);

try {
    FiniteMath::fv(-2.0, 10.0, -100.0, 0.0, When::End);
} catch (FiniteMathException $e) {
    printf("error: %s, input %s\n", $e->kind->name, $e->field);
}
