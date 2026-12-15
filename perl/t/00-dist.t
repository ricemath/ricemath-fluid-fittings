package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find         ();
use File::Spec         ();
use FindBin            ();
use ExtUtils::Manifest qw(maniread);

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );

my $metadata_re  = qr/(?:META|MYMETA)[.](?:yml|json)/xms;
my $makefile_re  = qr/Makefile(?:[.]old)?/xms;
my $generated_re = qr{\A(?:blib/|$makefile_re\z|$metadata_re\z|pm_to_blib\z)}xms;

my %on_disk;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $_;
            my $rel = File::Spec->abs2rel( $_, $root );
            $rel =~ s{\\}{/}gxms;
            return if $rel =~ $generated_re;
            $on_disk{$rel} = 1;
        },
    },
    $root,
);

my %listed = map { $_ => 1 } grep { $_ !~ $generated_re }
    keys %{ maniread( File::Spec->catfile( $root, 'MANIFEST' ) ) };

is( [ grep { !$listed{$_} } sort keys %on_disk ], [], 'every file of perl/ is in MANIFEST' );
is( [ grep { !$on_disk{$_} } sort keys %listed ], [], 'every MANIFEST line exists' );

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
my $version;
if ( -f $cargo ) {
    open my $cfh, '<', $cargo or croak "Cargo.toml: $!";
    while ( my $line = <$cfh> ) {
        if ( $line =~ m{\A version \s* = \s* "([^"]+)"}xms ) { $version = $1; last }
    }
    close $cfh or croak "Cargo.toml: $!";
}

require Math::RiceMath::FluidFittings;
if ( -f $cargo ) {
    ok( defined $version, 'Cargo.toml has a version' );
    is( $Math::RiceMath::FluidFittings::VERSION =~ s/\A v//xmsr,
        $version, '$VERSION equals the Cargo.toml version' );
}
ok( Math::RiceMath::FluidFittings->can('import'), 'the module loads' );

# Repo-only: the CPAN publish workflow. Not run from an unpacked tarball.
my $workflow = File::Spec->catfile( $root, File::Spec->updir, '.github', 'workflows', 'cpan.yml' );
if ( -e File::Spec->catfile( $root, File::Spec->updir, '.git' ) ) {
    ok( -f $workflow, 'cpan.yml workflow exists' );
    my $yaml = do {
        local $/ = undef;
        open my $wfh, '<', $workflow or croak "cpan.yml: $!";
        my $text = <$wfh>;
        close $wfh or croak "cpan.yml: $!";
        $text;
    };
    like( $yaml, qr/^\s*tags:/xms,                    'has a tag trigger' );
    like( $yaml, qr/'v\*'/xms,                        'triggers on v* tags' );
    like( $yaml, qr/'perl-v\*'/xms,                   'triggers on perl-v* tags' );
    like( $yaml, qr/^\s*workflow_dispatch:/xms,       'triggers on workflow_dispatch' );
    like( $yaml, qr/cargo\s+build/xms,                'builds with cargo in release mode' );
    like( $yaml, qr/ricemath-fluid-fittings-capi/xms, 'builds the C library package' );
    like( $yaml, qr/Math-RiceMath-FluidFittings-\*[.]tar[.]gz/xms, 'tests the unpacked tarball' );
    like( $yaml, qr{fastapi[.]metacpan[.]org/v1/release/}xms,      'checks MetaCPAN releases' );
    like( $yaml, qr/Math-RiceMath-FluidFittings-/xms, 'checks the distribution on MetaCPAN' );
    like( $yaml, qr/environment:\s*cpan/xms,          'publish uses environment cpan' );
    like( $yaml, qr/if:\s*github[.]event_name/xms,    'publish checks the event name' );
    like( $yaml, qr/==\s*'push'/xms,                  'publish is restricted to push events' );
    like( $yaml, qr/startsWith\(github[.]ref,\s*'refs\/tags\/v'\)/xms, 'publish accepts v* tags' );
    like(
        $yaml,
        qr/startsWith\(github[.]ref,\s*'refs\/tags\/perl-v'\)/xms,
        'publish accepts perl-v* tags'
    );
    like( $yaml, qr/cpan-upload/xms,      'uploads with cpan-upload' );
    like( $yaml, qr/\$PAUSE_USER/xms,     'uses the PAUSE username' );
    like( $yaml, qr/\$PAUSE_PASSWORD/xms, 'uses the PAUSE password' );
}

done_testing;

1;
