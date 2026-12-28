<?php

declare(strict_types=1);

// The page php/README.md: run each example and compare its output; each method has a line.

require __DIR__ . '/bootstrap.php';

use RiceMath\FluidFittings\FluidFittings;

$root = dirname(__DIR__, 2);
$page = (string) file_get_contents($root . '/php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says in preparation');
check(!str_contains($page, 'composer require ricemath/'), 'the page has a composer require line');
check(str_contains($page, '## Release notes'), 'no Release notes');
check(str_contains($page, 'ffi.enable'), 'the page does not explain ffi.enable');
check(str_contains($page, 'preload'), 'the page does not explain preloading');

$composer = json_decode((string) file_get_contents($root . '/php/composer.json'), true, 512, JSON_THROW_ON_ERROR);
check($composer['name'] === 'ricemath/fluid-fittings', 'composer name');
check($composer['require']['php'] === '>=8.2' && isset($composer['require']['ext-ffi']), 'composer require');
check(count($composer['require']) === 2, 'composer: no other package');

$count = preg_match_all('/```php\n(.*?)```\s*\nOutput:\s*\n\s*```text\n(.*?)```/s', $page, $found, PREG_SET_ORDER);
check($count >= 2, 'the page needs a complete example and an error example, each with its output');
$dir = $root . '/target/php';
if (!is_dir($dir)) {
    mkdir($dir, 0o777, true);
}
$line = "require __DIR__ . '/vendor/autoload.php';";
foreach ($found as $i => [, $code, $expected]) {
    check(str_contains($code, $line), "example $i has no autoload line");
    $file = "$dir/example_$i.php";
    file_put_contents($file, str_replace($line, "require '" . __DIR__ . "/bootstrap.php';", $code));
    $cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 ' . escapeshellarg($file);
    $output = [];
    exec($cmd . ' 2>&1', $output, $status);
    $text = implode("\n", $output) . "\n";
    check($status === 0, "example $i exit code $status: $text");
    check($text === $expected, "example $i output differs:\n$text--- expected:\n$expected");
}

$methods = array_filter(
    get_class_methods(FluidFittings::class),
    static fn (string $m): bool => !str_starts_with($m, '__'),
);
check(count($methods) > 0, 'no methods');
$missing = [];
foreach ($methods as $method) {
    if (!str_contains($page, '`' . $method . '`')) {
        $missing[] = $method;
    }
}
check($missing === [], 'methods with no line on the page: ' . implode(', ', $missing));
echo 'page_test: ok (' . $count . ' examples, ' . count($methods) . " methods on the page)\n";
