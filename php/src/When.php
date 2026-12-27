<?php

declare(strict_types=1);

namespace RiceMath\FiniteMath;

/** When a payment falls inside a period. */
enum When: int
{
    case End = 0;
    case Begin = 1;
}
