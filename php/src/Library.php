<?php

declare(strict_types=1);

namespace RiceMath\FiniteMath;

/** Load the C library and move values between PHP and C memory. */
final class Library
{
    public const ENV = 'RICEMATH_FINITE_MATH_LIB';

    private static ?\FFI $ffi = null;

    private function __construct()
    {
    }

    /** Return the file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => 'ricemath_finite_math_capi.dll',
            'Darwin' => 'libricemath_finite_math_capi.dylib',
            default => 'libricemath_finite_math_capi.so',
        };
    }

    /** Forget the loaded library (used by tests). */
    public static function reset(): void
    {
        self::$ffi = null;
    }

    /** Return the FFI object. Order: the environment variable, php/lib/, the system search. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load(getenv(self::ENV) ?: null, dirname(__DIR__) . '/lib');
    }

    /** Load the library from the places in order, and name each place in the error. */
    public static function load(?string $env, string $libDir): \FFI
    {
        $cdef = (string) file_get_contents(__DIR__ . '/declarations.h');
        $places = [];
        if ($env !== null) {
            $places[] = [self::ENV . '=' . $env, $env];
        }
        $places[] = ['folder ' . $libDir, $libDir . '/' . self::fileName()];
        $places[] = ['system search', self::fileName()];
        $tried = [];
        foreach ($places as [$label, $path]) {
            if (str_contains($path, '/') && !is_file($path)) {
                $tried[] = "{$label}: no file {$path}";
                continue;
            }
            try {
                return \FFI::cdef($cdef, $path);
            } catch (\Throwable $e) {
                $tried[] = "{$label}: {$path}: " . $e->getMessage();
            }
        }
        $reason = 'cannot load the C library ' . self::fileName() . '. Tried: ' . implode('; ', $tried);
        throw new FiniteMathException(ErrorKind::InvalidInput, 0, $reason, 'library');
    }

    /** Return the version text of the C library. */
    public static function version(): string
    {
        return self::ffi()->rm_finite_version();
    }

    /** Return the kind number of an error code. */
    public static function kindOf(int $code): int
    {
        return self::ffi()->rm_finite_error_kind($code);
    }

    /** Return the kind name of an error code. */
    public static function kindName(int $code): string
    {
        return self::ffi()->rm_finite_error_kind_name($code);
    }

    /** Return the name of a status number. */
    public static function statusName(int $status): string
    {
        return self::ffi()->rm_finite_status_name($status);
    }

    /** Check a uint32 input. */
    public static function u32(int $v, string $name): int
    {
        if ($v < 0 || $v > 4294967295) {
            throw FiniteMathException::invalid($name, 'the value is not in 0 to 4294967295');
        }
        return $v;
    }

    /** Check an int32 input. */
    public static function i32(int $v, string $name): int
    {
        if ($v < -2147483648 || $v > 2147483647) {
            throw FiniteMathException::invalid($name, 'the value does not fit in 32 bits');
        }
        return $v;
    }

    /** Check a size input. */
    public static function size(int $v, string $name): int
    {
        if ($v < 0) {
            throw FiniteMathException::invalid($name, 'the value is negative');
        }
        return $v;
    }

    /** Allocate a C array of at least one element. */
    public static function buffer(\FFI $ffi, string $ctype, int $count): \FFI\CData
    {
        if ($count < 0) {
            throw FiniteMathException::invalid('length', 'a length is negative');
        }
        return $ffi->new($ctype . '[' . max(1, $count) . ']');
    }

    /**
     * Copy a PHP list into a C array. The length must be the expected one.
     *
     * @param array<int|float> $values
     */
    public static function inArray(\FFI $ffi, string $ctype, int $expected, array $values, string $name): \FFI\CData
    {
        $values = array_values($values);
        if (count($values) !== $expected) {
            throw new FiniteMathException(
                ErrorKind::LengthMismatch,
                ErrorKind::LengthMismatch->value,
                "the array has " . count($values) . " elements, expected {$expected}",
                $name,
                null,
                $expected,
                count($values),
            );
        }
        $buf = self::buffer($ffi, $ctype, $expected);
        $isInt = str_contains($ctype, 'int');
        foreach ($values as $i => $v) {
            if ($isInt && !is_int($v)) {
                throw FiniteMathException::invalid($name, 'the element is not an integer');
            }
            $buf[$i] = $isInt ? $v : (float) $v;
        }
        return $buf;
    }

    /**
     * Read a C array into a PHP list.
     *
     * @return list<int|float>
     */
    public static function toList(\FFI\CData $buf, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; $i++) {
            $out[] = $buf[$i];
        }
        return $out;
    }

    /**
     * Read C records into a list of objects.
     *
     * @param class-string $class
     * @return list<object>
     */
    public static function records(\FFI\CData $buf, int $count, string $class): array
    {
        $out = [];
        for ($i = 0; $i < $count; $i++) {
            $out[] = $class::fromC($buf[$i]);
        }
        return $out;
    }
}
