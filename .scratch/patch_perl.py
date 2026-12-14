import re
p = 'perl/MANIFEST'
s = [l for l in open(p).read().split('\n') if l]
s += ['Changes', 'LICENSE', 'README.md', 't/01-smoke.t']
open(p, 'w').write('\n'.join(s) + '\n')

p = 'perl/Makefile.PL'
s = open(p).read()
s = s.replace("    MIN_PERL_VERSION", "    AUTHOR           => 'Kevin J. Rice <info@ricemath.com>',\n    MIN_PERL_VERSION")
s = s.replace("        license     => [qw(mit apache_2_0)],\n", """        license     => [qw(mit apache_2_0)],
        resources   => {
            homepage =>
                'https://github.com/ricemath/ricemath-fluid-fittings/blob/HEAD/docs/perl.md',
            repository => {
                type => 'git',
                url  => 'https://github.com/ricemath/ricemath-fluid-fittings.git',
                web  => 'https://github.com/ricemath/ricemath-fluid-fittings',
            },
            bugtracker => { web => 'https://github.com/ricemath/ricemath-fluid-fittings/issues' },
        },
""")
open(p, 'w').write(s)

p = 'perl/t/00-dist.t'
s = open(p).read()
s = s.replace("            $on_disk{$rel} = 1;",
 "            return if $rel =~ m{\\A (?: META[.](?:yml|json) | MYMETA[.].* | Makefile | pm_to_blib | blib(?:/.*)? | MANIFEST[.]bak ) \\z}xms;\n            $on_disk{$rel} = 1;")
a = s.index("my $cargo =")
b = s.index("require Math::RiceMath::FluidFittings;")
s = s[:a] + """my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
my $version;
if ( -f $cargo ) {
    open my $cfh, '<', $cargo or croak "Cargo.toml: $!";
    while ( my $line = <$cfh> ) {
        if ( $line =~ m{\\A version \\s* = \\s* "([^"]+)"}xms ) { $version = $1; last }
    }
    close $cfh or croak "Cargo.toml: $!";
}

""" + s[b:]
s = s.replace("""ok( defined $version, 'Cargo.toml has a version' );
is( $Math::RiceMath::FluidFittings::VERSION, $version, '$VERSION equals the Cargo.toml version' );""", """if ( -f $cargo ) {
    ok( defined $version, 'Cargo.toml has a version' );
    is( $Math::RiceMath::FluidFittings::VERSION =~ s/\\A v//xmsr,
        $version, '$VERSION equals the Cargo.toml version' );
}""")
open(p, 'w').write(s)

skip = "plan skip_all => 'repository checkout required'\n    if !-e \"$FindBin::Bin/../../.git\";\n"
for f, anchor in (('20-docs.t', "my $root = "), ('21-dist.t', "my ($make)")):
    p = 'perl/t/' + f
    s = open(p).read()
    s = s.replace(anchor, skip + anchor, 1)
    s = s.replace("'Math-RiceMath-FluidFittings-*.tar.gz'", "'Math-RiceMath-FluidFittings-v0.1.1.tar.gz'")
    open(p, 'w').write(s)

p = 'perl/t/10-replay.t'
s = open(p).read()
s = s.replace("use Replay ();\n", """use Replay ();

plan skip_all => 'repository checkout required for replay results'
    if !defined $ENV{RICEMATH_FLUID_FITTINGS_RESULTS}
    && !-e "$FindBin::Bin/../../.git";
""", 1)
open(p, 'w').write(s)
