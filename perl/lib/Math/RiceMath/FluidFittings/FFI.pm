package Math::RiceMath::FluidFittings::FFI;
use strict;
use warnings;
{

    package Math::RiceMath::FluidFittings::FFI::Detail;    ## no critic (Modules::ProhibitMultiplePackages) -- Keep the private ABI buffer with its loader.
    use strict;
    use warnings;
    my $size   = 208;
    my @layout = (
        [ code           => 0,  'l<' ],
        [ set            => 4,  'L<' ],
        [ expected       => 8,  'Q<' ],
        [ found          => 16, 'Q<' ],
        [ index          => 24, 'Q<' ],
        [ expected_value => 32, 'd<' ],
        [ found_value    => 40, 'd<' ],
    );
    for my $row (@layout) {
        my ( $name, $offset, $template ) = @{$row};
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the field readers and writers.
        *{$name} = sub {
            my ( $self, @value ) = @_;
            if (@value) {
                substr(
                    ${$self}, $offset,
                    length pack( $template, 0 ),
                    pack( $template, $value[0] )
                );
                return $value[0];
            }
            return unpack $template, substr ${$self}, $offset;
        };
    }
    for my $row ( [ field => 48, 32 ], [ reason => 80, 128 ] ) {
        my ( $name, $offset, $length ) = @{$row};
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the text readers.
        *{$name} = sub { my ($self) = @_; return unpack q{Z*}, substr ${$self}, $offset, $length };
    }
    sub new { my ($class) = @_; my $buffer = "\0" x $size; return bless \$buffer, $class }
    sub size { my ($self) = @_; return length ${$self} }

    sub pointer {
        my ($self) = @_;
        require FFI::Platypus::Buffer;
        return ( FFI::Platypus::Buffer::scalar_to_buffer( ${$self} ) )[0];
    }

}
use File::Basename                       qw(dirname);
use File::Spec                           ();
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

# Zero based positions of the arguments that the C library takes as sint32.
my %integer_at = (
    rm_fluidfittings_orifice_coefficient   => [3],
    rm_fluidfittings_mass_flow             => [0],
    rm_fluidfittings_differential_pressure => [0],
);

sub function {
    my ( $class, $name, $type, $count ) = @_;
    my ($base) = $name =~ m{\A (.+?) (?: _f32 )? \z}xms;
    my %int = map { $_ => 1 } @{ $integer_at{$base} // [] };
    if ( !$ffi ) {
        require FFI::Platypus;
        my $loaded = FFI::Platypus->new( api => 2 );
        $loaded->lib( $class->library );
        $ffi = $loaded;
    }
    my @types = map { $int{$_} ? 'sint32' : $type } 0 .. $count - 1;
    return $ffi->function( $name, [ @types, "$type*", 'opaque' ], 'sint32' );
}
1;
__END__
=head1 NAME

Math::RiceMath::FluidFittings::FFI - internal C loader and ABI record

=head1 DESCRIPTION

Uses C<RICEMATH_FLUID_FITTINGS_LIB> when set, otherwise the repository release
library. Each call owns a detail buffer matching the 208-byte C header layout.
The current header has scalar outputs and no result structs.

=cut
