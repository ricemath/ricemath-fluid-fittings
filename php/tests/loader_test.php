<?php

declare(strict_types=1);

// The loader order, and the error that names what was tried.

require __DIR__ . '/bootstrap.php';

use RiceMath\FluidFittings\ErrorKind;
use RiceMath\FluidFittings\FluidFittingsException;
use RiceMath\FluidFittings\Library;

$name = Library::fileName();
$list = Library::candidates('/some/where/lib.so', '/pkg/lib');
check($list === ['/some/where/lib.so', '/pkg/lib' . DIRECTORY_SEPARATOR . $name, $name], 'order with the variable');
$list = Library::candidates(null, '/pkg/lib/');
check($list === ['/pkg/lib' . DIRECTORY_SEPARATOR . $name, $name], 'order without the variable');
check(Library::candidates('', '/pkg/lib') === $list, 'an empty variable is no variable');

try {
    Library::open(['/no/such/first.so', '/no/such/second.so'], 'int f(void);');
    check(false, 'no exception when no library loads');
} catch (FluidFittingsException $e) {
    check($e->kind === ErrorKind::LibraryNotFound, 'kind');
    $text = $e->getMessage();
    check(str_contains($text, '/no/such/first.so') && str_contains($text, '/no/such/second.so'), 'names the places');
    check(strpos($text, 'first') < strpos($text, 'second'), 'keeps the order');
    check(str_contains($text, Library::ENV), 'names the variable');
}

$good = getenv(Library::ENV);
check($good !== false && $good !== '', 'the test needs ' . Library::ENV);
$ffi = Library::open(['/no/such/first.so', $good], (string) file_get_contents(__DIR__ . '/../src/declarations.h'));
check($ffi->rm_fluidfittings_version() !== '', 'the second place loads');
echo "loader_test: ok\n";
