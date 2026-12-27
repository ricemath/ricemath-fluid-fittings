package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin                       ();
use Math::RiceMath::FluidFittings ();
use File::Temp                    qw(tempfile);

plan skip_all => 'repository checkout required'
    if !-e "$FindBin::Bin/../../.git";
my $root = "$FindBin::Bin/../..";

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "$path: $!";
    return $text;
}

# Given the document and example, when checked, then their source and output agree.
my $doc      = read_text("$root/docs/perl.md");
my $script   = read_text("$root/perl/examples/example.pl");
my ($source) = $doc =~ m{^```perl\n(.*?)^```$}xms;
is( $source, $script, 'document Perl block equals examples/example.pl' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ($expected) = $doc =~ m{\Q$marker\E \s* ^```text\n (.*?) ^```$}xms;
ok( defined $expected, 'document has the marked expected output block' );
open my $pipe, '-|', $^X, "-I$root/perl/lib", "$root/perl/examples/example.pl"
    or croak "example: $!";
my @actual  = <$pipe>;
my $success = close $pipe;
ok( $success, 'example exits successfully' );
my @expected = split /(?<=\n)/xms, $expected // q{};
is( scalar @actual, scalar @expected, 'example output line count' );

for my $i ( 0 .. $#expected ) {
    is( $actual[$i], $expected[$i], 'example output line ' . ( $i + 1 ) );
}

# Given each example of the page with an output, when it runs alone in a new process, then it prints that output.
# The examples that call a withdrawn function (docs/withdrawn.txt) raise NoValue: they are named here until the
# owner decides whether they stay on the page.
my %withdrawn = map { $_ => 1 } qw(
    cv_to_kv kv_to_cv k_to_kv kv_to_k orifice_quarter_circle_coefficient
    isa_1932_nozzle_coefficient long_radius_nozzle_coefficient venturi_nozzle_coefficient
);
my $example_count = 0;
my $perl_block    = qr{^```perl\n (.*?) ^```\n}xms;
my $text_block    = qr{\s* (?:<!--[^\n]*-->\n \s*)? ^```text\n (.*?) ^```$}xms;

while ( $doc =~ m{$perl_block$text_block}xmsg ) {
    my ( $example, $output ) = ( $1, $2 );
    $example_count++;
    next if grep { $example =~ m{(?<![\w:])\Q$_\E\b}xms } keys %withdrawn;
    my ( $fh, $file ) = tempfile( 'example_XXXXXX', SUFFIX => '.pl', TMPDIR => 1, UNLINK => 1 );
    print {$fh} $example or croak "$file: $!";
    close $fh            or croak "$file: $!";
    open my $run, '-|', $^X, "-I$root/perl/lib", $file or croak "example: $!";
    my $printed = do { local $/ = undef; <$run> };
    ok( close($run), "example $example_count exits successfully" );
    is( $printed, $output, "example $example_count prints its output" );
}
cmp_ok( $example_count, '>=', 40, 'the page has its examples' );

for my $name (@Math::RiceMath::FluidFittings::EXPORT_OK) {
    like( $doc, qr/`\Q$name\E`/xms, "$name is documented" );
}
done_testing;
1;
