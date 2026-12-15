package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find                         ();
use File::Spec                         ();
use File::Temp                         qw(tempfile);
use FindBin                            ();
use Pod::Checker                       ();
use Math::RiceMath::FluidFittings      ();
use Math::RiceMath::FluidFittings::FFI ();

my $root = File::Spec->rel2abs("$FindBin::Bin/..");
my $lib  = File::Spec->catdir( $root, 'lib' );

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "$path: $!";
    return $text;
}

# Given function examples, when run together, then each call is valid Perl.
sub check_examples {
    my ($pod) = @_;
    my @examples = $pod =~ m{^[ ]{4}my\s+\$value\s*=\s* ([^\n]+)}xmsg;
    is( scalar @examples, 38, 'each calculation has a usage example' );
    my ( $example_fh, $example_path ) = tempfile( SUFFIX => '.pl', UNLINK => 1 );
    print {$example_fh} "use strict; use warnings;\n",
        'use Math::RiceMath::FluidFittings qw(',
        join( q{ }, @Math::RiceMath::FluidFittings::EXPORT_OK ), ");\n",
        join( "\n", map {"{ my \$value = $_ }"} @examples )
        or croak "write examples: $!";
    close $example_fh or croak "close examples: $!";
    alarm 10;
    my $status = system $^X, "-I$lib", $example_path;
    alarm 0;
    is( $status, 0, 'all function examples run successfully' );
    return;
}

# Given installed modules, when parsed, then all POD has no errors or warnings.
my @modules;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub { push @modules, $_ if -f $_ && /[.]pm\z/xms },
    },
    $lib,
);
ok( scalar @modules, 'found modules under lib/' );
for my $path ( sort @modules ) {
    my $diagnostics = q{};
    open my $output, '>', \$diagnostics or croak "POD diagnostics: $!";
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file( $path, $output );
    close $output or croak "POD diagnostics: $!";
    is( $checker->num_errors,   0, "$path has no POD errors" )   or diag $diagnostics;
    is( $checker->num_warnings, 0, "$path has no POD warnings" ) or diag $diagnostics;
}

# Given the main POD, when indexed, then CPAN sections and all exports have content.
my $text = read_text( File::Spec->catfile( $lib, qw(Math RiceMath FluidFittings.pm) ) );
my ($pod) = $text =~ m{^__END__\s*\n(.*)}xms;
$pod //= q{};
my @required = (
    'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
    'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
    'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
    'COPYRIGHT AND LICENSE',
);
my @sections = $pod =~ m{^=head1\s+([^\n]+)}xmsg;
is( \@sections, \@required, 'all 13 required sections occur in order' );
like( $pod, qr{https://justanyone[.]com}xms, 'author home page is linked' );
my %documented;

while ( $pod =~ m{^=head2\s+([^\n]+)\n(.*?)(?=^=head[12]|^=cut|\z)}xmsg ) {
    my ( $heading, $body ) = ( $1, $2 );
    next if $body !~ /\S/xms;
    $documented{$_} = 1 for $heading =~ /\b([a-z][a-z0-9_]*)\s*\(/xmsg;
}
for my $name (@Math::RiceMath::FluidFittings::EXPORT_OK) {
    ok( $documented{$name}, "$name has a nonempty head2 entry" );
}

# Given SYNOPSIS, when run by Perl, then it prints calculated results and exits zero.
my ($synopsis) = $pod =~ m{^=head1\s+SYNOPSIS\n(.*?)(?=^=head1)}xms;
$synopsis //= q{};
my $code = join q{}, map {s/^[ ]{4}//xmsr} grep {/^[ ]{4}/xms} split /(?<=\n)/xms, $synopsis;
like( $code, qr/use\s+strict\s*;/xms,                           'synopsis enables strict' );
like( $code, qr/use\s+warnings\s*;/xms,                         'synopsis enables warnings' );
like( $code, qr/use\s+Math::RiceMath::FluidFittings\s+qw\(/xms, 'synopsis imports functions' );
unlike(
    $code,
    qr/\$ (?: Math::RiceMath::FluidFittings:: )? VERSION\b/xms,
    'synopsis does not just print VERSION'
);
my $native   = eval { Math::RiceMath::FluidFittings::FFI->library };
my $error    = $@;
my $explicit = grep { defined $ENV{$_} && $ENV{$_} ne q{} }
    qw(RICEMATH_FLUIDFITTINGS_LIB RICEMATH_FLUID_FITTINGS_LIB);
SKIP: {
    skip 'no native library on this machine', 4
        if !$explicit
        && ref $error
        && $error->isa('Math::RiceMath::FluidFittings::Error::LibraryNotFound');
    my ( $fh, $path ) = tempfile( SUFFIX => '.pl', UNLINK => 1 );
    print {$fh} $code or croak "write synopsis: $!";
    close $fh         or croak "close synopsis: $!";
    local $SIG{ALRM} = sub { croak 'synopsis exceeded 10 seconds' };
    alarm 10;
    open my $pipe, '-|', $^X, "-I$lib", $path or croak "run synopsis: $!";
    my $output  = do { local $/ = undef; <$pipe> };
    my $success = close $pipe;
    alarm 0;
    ok( $success, 'synopsis exits zero' );
    like( $output // q{}, qr/\S/xms, 'synopsis prints results' );

    check_examples($pod);
}

# Given Changes, when read, then it names the current module version.
my $changes = File::Spec->catfile( $root, 'Changes' );
ok( -f $changes, 'Changes exists' );
my $version = $Math::RiceMath::FluidFittings::VERSION =~ s/\A v//xmsr;
like( read_text($changes), qr/^v?\Q$version\E\s*$/xms, 'Changes names current version' );
done_testing;
1;
