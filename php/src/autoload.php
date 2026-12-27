<?php

declare(strict_types=1);

// Load the classes of this package without Composer.
foreach (['When', 'ErrorKind', 'FiniteMathException', 'Library', 'Note', 'Types', 'FiniteMath'] as $name) {
    require_once __DIR__ . '/' . $name . '.php';
}
