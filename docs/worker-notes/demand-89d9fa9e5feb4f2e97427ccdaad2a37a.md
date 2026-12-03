Review failure: gate `perl -c` on FFI.pm died because `use FFI::Platypus` is compile-time and the module is not installed.
Fix: FFI.pm loads FFI::Platypus with `require` at first call, so `perl -c` and podchecker pass without it; the prove step already skips when it is missing.
Perltidy alignment of the `use` lines adjusted by hand (could not run perltidy here: command needs approval).
Not run: gate, perl -c (approval needed for these commands).
