<?php

declare(strict_types=1);

// Replay the rows of the repository test tables (the rows that the Java replay uses).
// The tolerances are the ones of java/src/test/java/ReplayTest.java.

require __DIR__ . '/bootstrap.php';

use RiceMath\FluidFittings\ErrorKind;
use RiceMath\FluidFittings\FluidFittings;
use RiceMath\FluidFittings\FluidFittingsException;
use RiceMath\FluidFittings\Meter;
use RiceMath\FluidFittings\Taps;

function number(string $s): float
{
    return match ($s) {
        'nan' => NAN,
        'inf', '+inf' => INF,
        '-inf' => -INF,
        default => (float) $s,
    };
}

function fmt(float $v): string
{
    return var_export($v, true);
}

function camel(string $name): string
{
    $parts = explode('_', $name);

    return array_shift($parts) . implode('', array_map('ucfirst', $parts));
}

/** @return array{list<string>, list<string>} */
function read_withdrawn(string $root): array
{
    $whole = [];
    $byMeter = [];
    foreach (file($root . '/docs/withdrawn.txt', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        $name = explode("\t", $line, 2)[0];
        if (str_contains($name, '[')) {
            $byMeter[] = substr($name, 0, (int) strpos($name, '['));
        } elseif ($name !== '') {
            $whole[] = $name;
        }
    }

    return [$whole, $byMeter];
}

/**
 * @param list<float> $args
 * @return array<int, int|float|Meter|Taps>
 */
function convert(ReflectionMethod $method, array $args): array
{
    $params = $method->getParameters();
    if (count($params) !== count($args)) {
        throw new LogicException($method->getName() . ': ' . count($params) . ' parameters, '
            . count($args) . ' arguments');
    }
    $out = [];
    foreach ($params as $i => $param) {
        $type = (string) $param->getType();
        $out[] = match ($type) {
            Meter::class => Meter::from((int) $args[$i]),
            Taps::class => Taps::from((int) $args[$i]),
            default => $args[$i],
        };
    }

    return $out;
}

/**
 * @param list<string> $failures
 * @param list<string> $whole
 * @param list<string> $byMeter
 */
function run(string $file, bool $single, array &$failures, array $whole, array $byMeter): int
{
    $eps = $single ? 2 ** -23 : 2 ** -52;
    $last = [];
    $rows = 0;
    $errorRows = 0;
    foreach (file($file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line === '' || $line[0] === '#' || str_starts_with($line, "function\t")) {
            continue;
        }
        $f = explode("\t", $line);
        $args = [];
        for ($i = 1; $i < 8; $i++) {
            if ($f[$i] !== '-') {
                $args[] = number($f[$i]);
            }
        }
        if (in_array($f[0], $whole, true)) {
            continue;
        }
        if (in_array($f[0], $byMeter, true) && $args !== [] && in_array((int) $args[0], [3, 4, 5], true)) {
            continue;
        }
        $method = new ReflectionMethod(FluidFittings::class, camel($f[0]) . ($single ? 'F32' : ''));
        $at = $file . ' ' . $f[0] . '(' . implode(', ', array_map('fmt', $args)) . ')';
        $rows++;
        try {
            $y = $method->invokeArgs(null, convert($method, $args));
        } catch (FluidFittingsException $x) {
            if ($f[8] === '-') {
                $failures[] = "$at: unexpected " . $x->getMessage();
                continue;
            }
            $errorRows++;
            $ok = $f[8] === 'NoValue'
                ? $x->kind === ErrorKind::NoValue
                : $x->kind === ErrorKind::InvalidInput && $f[8] === 'InvalidInput:' . $x->field;
            if (!$ok) {
                $failures[] = "$at: expected {$f[8]}, got " . $x->getMessage();
            }
            continue;
        }
        if ($f[8] !== '-') {
            $failures[] = "$at: expected {$f[8]}, got " . fmt($y);
            continue;
        }
        $o = number($f[9]);
        $bound = number($f[11]) * $eps * number($f[10]);
        if (!(abs($y - $o) <= $bound)) {
            $failures[] = "$at: got " . fmt($y) . ", oracle " . fmt($o) . ", bound " . fmt($bound) . "";
        }
        if ($f[12] !== '-') {
            $x = number($f[12]);
            if (!(abs($y - $x) <= $bound + abs($x - $o))) {
                $failures[] = "$at: got " . fmt($y) . ", reference " . fmt($x);
            }
        }
        if ($f[13] !== '-') {
            $prev = $last[$f[14]] ?? null;
            if ($prev !== null) {
                $step = $f[13] === 'up' ? $y - $prev[0] : $prev[0] - $y;
                if (!(-$step <= 2 * max($bound, $prev[1]))) {
                    $failures[] = "$at: not {$f[13]}: " . fmt($prev[0]) . " then " . fmt($y);
                }
            }
            $last[$f[14]] = [$y, $bound];
        }
    }
    if ($rows < 1000 || $errorRows < 100) {
        $failures[] = "$file: too few rows: $rows, $errorRows";
    }

    return $rows;
}

$root = dirname(__DIR__, 2);
$dir = $argv[1] ?? $root . '/tests/fixtures';
$failures = [];
[$whole, $byMeter] = read_withdrawn($root);
$a = run($dir . '/values.tsv', false, $failures, $whole, $byMeter);
$b = run($dir . '/values_f32.tsv', true, $failures, $whole, $byMeter);

// A function with no replay data is named here with the reason. It is not a failure.
$seen = [];
foreach ([$dir . '/values.tsv', $dir . '/values_f32.tsv'] as $file) {
    foreach (file($file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        $seen[explode("\t", $line)[0]] = true;
    }
}
$all = [];
foreach (get_class_methods(FluidFittings::class) as $name) {
    if (!preg_match('/(Measured|Propagate)$/', $name)) {
        $all[] = $name;
    }
}
$noData = [];
foreach ($all as $name) {
    $snake = strtolower((string) preg_replace('/([A-Z]|(?<=[a-z])(?=\d))/', '_$1', preg_replace('/F32$/', '', $name)));
    if (!isset($seen[$snake]) && !isset($seen[str_replace('_', '', $snake)])) {
        $noData[$name] = true;
    }
}
foreach (array_keys($noData) as $name) {
    echo "replay_test: no replay data for $name: the test tables have no row for it\n";
}

if ($failures !== []) {
    foreach (array_slice($failures, 0, 20) as $line) {
        fwrite(STDERR, $line . "\n");
    }
    fwrite(STDERR, 'replay_test: ' . count($failures) . " failed rows\n");
    exit(1);
}
echo "replay_test: ok ($a f64 rows, $b f32 rows)\n";
