<?php

declare(strict_types=1);

namespace RiceMath\FiniteMath;

/** The kind of an error of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case LengthMismatch = 2;
    case Singular = 3;
    case NoValue = 4;
    case NoSolution = 5;
    case NullPointer = 6;
    case Panic = 7;
    case UnknownError = 8;
    case InvalidStdDev = 16;

    /** Read the kind from an error code (kind + 256 * (position + 1)). */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code & 255) ?? self::UnknownError;
    }
}
