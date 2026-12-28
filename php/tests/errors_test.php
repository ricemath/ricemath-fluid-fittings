<?php

declare(strict_types=1);

// Errors, Measured results, notes and the gradient.

require __DIR__ . '/bootstrap.php';

use RiceMath\FluidFittings\ErrorKind;
use RiceMath\FluidFittings\FluidFittings as F;
use RiceMath\FluidFittings\FluidFittingsException;
use RiceMath\FluidFittings\Measured;
use RiceMath\FluidFittings\Meter;
use RiceMath\FluidFittings\Taps;

// An input that is not valid: kind, field, reason, status and position.
try {
    F::contractionSudden(-0.1, 0.05);
    check(false, 'no exception for a negative diameter');
} catch (FluidFittingsException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'kind');
    check($e->field === 'd1', 'field ' . $e->field);
    check($e->reason !== '', 'reason');
    check($e->argumentPosition === 0, 'position');
    check(($e->status & 255) === 1, 'status');
    check(str_contains($e->getMessage(), 'd1'), 'message names the field');
}

// The single precision form gives the same error.
try {
    F::contractionSuddenF32(-0.1, 0.05);
    check(false, 'no exception for f32');
} catch (FluidFittingsException $e) {
    check($e->kind === ErrorKind::InvalidInput && $e->field === 'd1', 'f32 error');
}

// NaN is not a valid input.
try {
    F::pressureDrop(NAN, 1000.0, 2.0);
    check(false, 'no exception for NaN');
} catch (FluidFittingsException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'NaN kind');
}

// Enums for the meter and the taps.
check(F::orificeCoefficient(0.1, 0.05, 1e5, Taps::Corner) > 0.5, 'orifice coefficient');
check(F::massFlow(Meter::OrificeCorner, 0.1, 0.05, 5000.0, 1000.0, 0.001, 1.0) > 0.0, 'mass flow');

// Error text of the C library.
check(F::errorKind(1 + 256) === 1, 'errorKind');
check(F::errorKindName(1) === 'invalid_input', 'errorKindName ' . F::errorKindName(1));
check(F::noteText(0) === 'no issue', 'noteText');
check(preg_match('/^\d+\.\d+\.\d+/', F::version()) === 1, 'version');

// Measured results.
$plain = F::cvToK(10.0, 0.05);
$m = F::cvToKMeasured(new Measured(10.0, 0.5), Measured::exact(0.05));
check($m->value === $plain, 'same bits as the plain call');
check(abs($m->stdDev - 13.356264) < 1e-6, 'std dev');
check($m->available && $m->warnings === [], 'available, no warning');
check(F::cvToKMeasured(Measured::exact(10.0), Measured::exact(0.05))->stdDev === 0.0, 'exact');
check(F::cvToKF32Measured(new Measured(10.0, 0.5), Measured::exact(0.05))->stdDev > 13.0, 'f32 measured');

$near = F::entranceAngledMeasured(new Measured(89.9, 0.1));
check($near->warnings === ['near_limit: angle'], 'warning ' . implode(',', $near->warnings));
try {
    F::entranceAngledMeasured(new Measured(-1.0, 0.1));
    check(false, 'no exception for a measured input out of range');
} catch (FluidFittingsException $e) {
    check($e->kind === ErrorKind::InvalidInput && $e->field === 'angle', 'measured error');
}

// Propagation with a gradient, with and without a correlation matrix.
$p = F::cvToKPropagate([10.0, 0.05], [0.5, 0.0]);
check(abs($p->stdDev - 13.356264) < 1e-6 && abs($p->gradient[0] + 26.712528) < 1e-6, 'propagate');
$c = F::cvToKPropagate([10.0, 0.05], [0.5, 0.0], [1.0, 0.0, 0.0, 1.0]);
check($c->value === $p->value && $c->stdDev === $p->stdDev, 'identity matrix');
try {
    F::cvToKPropagate([10.0], [0.5]);
    check(false, 'no exception for a short list');
} catch (InvalidArgumentException $e) {
    check(true, 'short list');
}

// The result classes are read-only.
try {
    (function () use ($m): void {
        $m->value = 1.0;
    })();
    check(false, 'a result can be changed');
} catch (Error $e) {
    check(true, 'readonly');
}
echo "errors_test: ok\n";
