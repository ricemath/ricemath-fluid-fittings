<?php

declare(strict_types=1);

namespace RiceMath\FluidFittings;

/** Helpers that the generated class FluidFittings uses. They are not part of the API. */
final class Native
{
    private static ?\FFI $ffi = null;

    /** Return the one FFI object of the process. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= Library::load();
    }

    /** Throw the error that a status code and a detail struct describe, when the status is not 0. */
    public static function check(int $status, \FFI\CData $detail): void
    {
        if ($status === 0) {
            return;
        }
        $set = (int) $detail->set;
        $field = \FFI::string($detail->field);
        $reason = \FFI::string($detail->reason);
        $kind = ErrorKind::fromCode($status);
        $position = ($status >> 8) > 0 ? ($status >> 8) - 1 : null;
        $text = $kind->value . ($field !== '' ? ': ' . $field : '') . ($reason !== '' ? ': ' . $reason : '');

        throw new FluidFittingsException(
            $kind,
            $text,
            $status,
            $field,
            $reason,
            $position,
            ($set & 1) !== 0 ? (int) $detail->expected : null,
            ($set & 2) !== 0 ? (int) $detail->found : null,
            ($set & 4) !== 0 ? (int) $detail->index : null,
            ($set & 8) !== 0 ? (float) $detail->expected_value : null,
            ($set & 16) !== 0 ? (float) $detail->found_value : null,
        );
    }

    /** Make an rm_measured struct (or the single precision type) from a Measured. */
    public static function measured(\FFI $ffi, string $type, Measured $m): \FFI\CData
    {
        $value = $ffi->new($type);
        $value->value = $m->value;
        $value->std_dev = $m->stdDev;

        return $value;
    }

    /**
     * Read the texts of a note.
     *
     * @param list<string> $names
     * @return list<string>
     */
    public static function warnings(int $note, array $names): array
    {
        if ($note === 0 || ($note & 255) !== 1) {
            return [];
        }
        $position = ($note >> 8) - 1;

        return ['near_limit' . (isset($names[$position]) ? ': ' . $names[$position] : '')];
    }

    /**
     * Make the result of a call with Measured inputs from the output struct.
     *
     * @param list<string> $names
     */
    public static function measuredResult(\FFI\CData $out, array $names): MeasuredResult
    {
        $note = (int) $out->note;

        return new MeasuredResult(
            (float) $out->value,
            (float) $out->std_dev,
            $note,
            ($note & 255) !== 2,
            self::warnings($note, $names),
        );
    }

    /**
     * Make the result of a propagation call.
     *
     * @param list<string> $names
     */
    public static function propagateResult(
        \FFI\CData $value,
        \FFI\CData $stdDev,
        \FFI\CData $note,
        \FFI\CData $grad,
        array $names,
    ): PropagateResult {
        $code = (int) $note->cdata;
        $gradient = [];
        foreach (array_keys($names) as $i) {
            $gradient[] = (float) $grad[$i];
        }

        return new PropagateResult(
            (float) $value->cdata,
            (float) $stdDev->cdata,
            $code,
            ($code & 255) !== 2,
            $gradient,
            self::warnings($code, $names),
        );
    }

    /**
     * Make a C array of doubles from a PHP list of the expected length.
     *
     * @param list<float|int> $values
     */
    public static function vector(\FFI $ffi, array $values, int $count): \FFI\CData
    {
        if (count($values) !== $count) {
            throw new \InvalidArgumentException("expected $count numbers, got " . count($values));
        }
        $array = $ffi->new("double[$count]");
        foreach (array_values($values) as $i => $v) {
            $array[$i] = (float) $v;
        }

        return $array;
    }

    /**
     * Make a C array for a row-major n by n matrix, or null for the identity.
     *
     * @param list<float|int>|null $matrix
     */
    public static function matrix(\FFI $ffi, ?array $matrix, int $count): ?\FFI\CData
    {
        return $matrix === null ? null : self::vector($ffi, $matrix, $count * $count);
    }
}
