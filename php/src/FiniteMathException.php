<?php

declare(strict_types=1);

namespace RiceMath\FiniteMath;

/** The one exception of this package. It carries the fields of the C error detail. */
final class FiniteMathException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly int $errorCode,
        public readonly string $reason,
        public readonly string $field = '',
        public readonly ?int $position = null,
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        $where = $field === '' ? '' : " (input {$field})";
        parent::__construct("{$kind->name}: {$reason}{$where}");
    }

    /** Make an exception for an invalid input found before the call. */
    public static function invalid(string $field, string $reason): self
    {
        return new self(ErrorKind::InvalidInput, ErrorKind::InvalidInput->value, $reason, $field);
    }

    /** Make an exception from a non-zero code and the C error detail. */
    public static function fromCode(int $code, \FFI\CData $detail): self
    {
        $set = $detail->set;
        $field = (string) strstr(\FFI::string($detail->field, 32) . "\0", "\0", true);
        $reason = (string) strstr(\FFI::string($detail->reason, 128) . "\0", "\0", true);
        return new self(
            ErrorKind::fromCode($code),
            $code,
            $reason,
            $field,
            $code >= 256 ? ($code >> 8) - 1 : null,
            ($set & 1) !== 0 ? (int) $detail->expected : null,
            ($set & 2) !== 0 ? (int) $detail->found : null,
            ($set & 4) !== 0 ? (int) $detail->index : null,
            ($set & 8) !== 0 ? (float) $detail->expected_value : null,
            ($set & 16) !== 0 ? (float) $detail->found_value : null,
        );
    }
}
