<?php

declare(strict_types=1);

// Each function of the C headers has a call in the wrapper, or a line in not-in-this-package.tsv.
// Arguments (optional): the folder of the headers, the folder of the PHP sources, the tsv file.

require __DIR__ . '/bootstrap.php';

$root = dirname(__DIR__, 2);
$headers = $argv[1] ?? $root . '/capi/include';
$sources = $argv[2] ?? $root . '/php/src';
$tsv = $argv[3] ?? $root . '/php/not-in-this-package.tsv';

/** @return list<string> */
function header_functions(string $dir): array
{
    $names = [];
    foreach (glob($dir . '/*.h') ?: [] as $file) {
        $text = (string) file_get_contents($file);
        $template = '';
        if (preg_match('/^#define RM_FF_PROPAGATE\(name\) int32_t (\S+?)\(/m', $text, $m)) {
            $template = $m[1];
        }
        foreach (explode("\n", $text) as $line) {
            if (preg_match('/^(?:int32_t|const char \*)\s*(rm_\w+)\(/', $line, $m)) {
                $names[] = $m[1];
            } elseif ($template !== '' && preg_match('/^RM_FF_PROPAGATE\((\w+)\);/', $line, $m)) {
                $names[] = str_replace('##name##', $m[1], $template);
            }
        }
    }

    return array_values(array_unique($names));
}

$names = header_functions($headers);
check($names !== [], 'no function found in the headers of ' . $headers);

$code = '';
foreach (glob($sources . '/*.php') ?: [] as $file) {
    $code .= (string) file_get_contents($file);
}
$reasons = [];
foreach (is_file($tsv) ? file($tsv, FILE_IGNORE_NEW_LINES) : [] as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $parts = explode("\t", $line, 2);
    check(count($parts) === 2 && trim($parts[1]) !== '', "line of the tsv has no reason: $line");
    $reasons[$parts[0]] = $parts[1];
}

$missing = [];
foreach ($names as $name) {
    $short = preg_replace('/^rm_fluid_?fittings_/', '', $name);
    $called = str_contains($code, '->' . $name . '(');
    if (!$called && !isset($reasons[$name]) && !isset($reasons[$short])) {
        $missing[] = $name;
    }
}
foreach ($missing as $name) {
    fwrite(STDERR, "no PHP call and no line in not-in-this-package.tsv: $name\n");
}
check($missing === [], 'coverage: ' . count($missing) . ' function(s) have no call and no reason');
echo 'coverage_test: ok (' . count($names) . " header functions, " . count($reasons) . " with a reason)\n";
