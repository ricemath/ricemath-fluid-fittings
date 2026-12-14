package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Cwd        qw(getcwd);
use File::Copy qw(copy);
use File::Find ();
use File::Path qw(make_path);
use File::Spec ();
use File::Temp qw(tempdir);
use FindBin    ();

plan skip_all => 'repository checkout required'
    if !-e "$FindBin::Bin/../../.git";
my ($make) = grep { -f $_ && -x _ }
    map { File::Spec->catfile( $_, 'make' ) } File::Spec->path;
plan skip_all => 'make is not installed; distribution checks need make' if !$make;

# Given the dist, when packaged outside the checkout, then no build files stay in it.
my $root = File::Spec->rel2abs("$FindBin::Bin/..");
my $temp = tempdir( 'fluidfittings-dist-XXXXXX', TMPDIR => 1, CLEANUP => 1 );
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            my $relative = File::Spec->abs2rel( $_, $root );
            my $target   = File::Spec->catfile( $temp, $relative );
            if ( -d $_ ) { make_path($target); return }
            copy( $_, $target ) or croak "copy $relative: $!";
        },
    },
    $root,
);
my $before = getcwd();
chdir $temp or croak "chdir temporary dist: $!";
{
    local $SIG{ALRM} = sub { croak 'distribution checks exceeded 50 seconds' };
    alarm 50;
    for my $command ( [ $^X, 'Makefile.PL' ], [ $make, 'distcheck' ], [ $make, 'dist' ] ) {
        open my $pipe, '-|', @{$command} or croak "run $command->[0]: $!";
        my $output  = do { local $/ = undef; <$pipe> };
        my $success = close $pipe;
        ok( $success, join q{ }, @{$command} ) or diag $output;
        unlike(
            $output,
            qr/(?:Not\s+in\s+MANIFEST|No\s+such\s+file)/xms,
            'distribution command reports no missing or unlisted files'
        );
    }
    alarm 0;
}
my @archives = glob 'Math-RiceMath-FluidFittings-v0.1.1.tar.gz';
is( scalar @archives, 1, 'make dist creates one tarball' );
ok( @archives && -s $archives[0], 'distribution tarball is nonempty' );
for my $path ( 'examples/example.pl', 't/20-docs.t', 't/21-dist.t' ) {
    open my $fh, '<', 'MANIFEST' or croak "MANIFEST: $!";
    my $manifest = do { local $/ = undef; <$fh> };
    close $fh or croak "MANIFEST: $!";
    like( $manifest, qr/^\Q$path\E$/xms, "$path is shipped" );
}
chdir $before or croak "restore directory: $!";
done_testing;
1;
