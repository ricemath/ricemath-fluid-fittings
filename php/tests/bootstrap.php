<?php

declare(strict_types=1);

// Load the package without Composer, and turn each PHP message into a failure.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    fwrite(STDERR, "PHP message: $text in $file:$line\n");
    exit(1);
});
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\FluidFittings\\';
    if (str_starts_with($class, $prefix)) {
        require __DIR__ . '/../src/' . substr($class, strlen($prefix)) . '.php';
    }
});

/** Stop the test with exit code 1 when the condition is false. */
function check(bool $ok, string $what): void
{
    if (!$ok) {
        fwrite(STDERR, "FAILED: $what\n");
        exit(1);
    }
}
