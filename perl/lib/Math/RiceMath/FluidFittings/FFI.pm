package Math::RiceMath::FluidFittings::FFI;
use strict;
use warnings;
{

    package Math::RiceMath::FluidFittings::FFI::Detail;    ## no critic (Modules::ProhibitMultiplePackages) -- Keep the private ABI record with its loader.
    use strict;
    use warnings;
    use FFI::Platypus::Record;
    record_layout_1(
        'sint32'      => 'code',
        'uint32'      => 'set',
        'uint64'      => 'expected',
        'uint64'      => 'found',
        'uint64'      => 'index',
        'double'      => 'expected_value',
        'double'      => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason',
    );

}
use File::Basename qw(dirname);
use File::Spec     ();
use FFI::Platypus;
use Math::RiceMath::FluidFittings::Error ();

my $root = File::Spec->rel2abs( dirname(__FILE__) );
$root = dirname($root) for 1 .. 5;
my $ffi;

sub library {
    my $extension = $^O eq 'darwin' ? 'dylib' : 'so';
    my $fallback  = File::Spec->catfile( $root, 'target', 'release',
        "libricemath_fluid_fittings_capi.$extension" );
    my $explicit = $ENV{RICEMATH_FLUID_FITTINGS_LIB};
    my $path     = defined $explicit ? $explicit : $fallback;
    if ( !-f $path ) {
        Math::RiceMath::FluidFittings::Error::LibraryNotFound->throw(
                  "C library not found: RICEMATH_FLUID_FITTINGS_LIB="
                . ( defined $explicit ? $explicit : '(unset)' )
                . "; fallback=$fallback" );
    }
    return $path;
}

sub function {
    my ( $class, $name, $type, $count ) = @_;
    if ( !$ffi ) {
        my $loaded = FFI::Platypus->new( api => 2 );
        $loaded->lib( $class->library );
        $ffi = $loaded;
    }
    return $ffi->function( $name,
        [ ( ($type) x $count ), "$type*", 'record(Math::RiceMath::FluidFittings::FFI::Detail)*' ],
        'sint32' );
}
1;
__END__
=head1 NAME

Math::RiceMath::FluidFittings::FFI - internal C loader and ABI record

=head1 DESCRIPTION

Uses C<RICEMATH_FLUID_FITTINGS_LIB> when set, otherwise the repository release
library. Each call owns a detail record matching the 208-byte C header layout.
The current header has scalar outputs and no result structs.

=cut
