<?php

declare(strict_types=1);

namespace RiceMath\FiniteMath;

/** Help for the note of a measured result. Read the note after every measured call. */
final class Note
{
    public const NEAR_LIMIT = 1;
    public const UNAVAILABLE = 2;

    private function __construct()
    {
    }

    /** Return the kind of a note: 0 for nothing to report. */
    public static function kind(int $note): int
    {
        return $note & 255;
    }

    /** Return the 0-based input position of a note, or null when it has none. */
    public static function position(int $note): ?int
    {
        return $note >= 256 ? ($note >> 8) - 1 : null;
    }

    /** Return the text of a note, from the C library. */
    public static function text(int $note): string
    {
        return Library::ffi()->rm_finite_math_note_text($note);
    }
}
