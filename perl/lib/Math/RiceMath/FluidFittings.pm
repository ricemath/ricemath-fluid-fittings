package Math::RiceMath::FluidFittings;

use strict;
use warnings;

use Exporter 'import';
use Carp                                 qw(croak);
use Math::RiceMath::FluidFittings::FFI   ();
use Math::RiceMath::FluidFittings::Error ();

our $VERSION   = 'v0.1.1';
our @EXPORT_OK = ();

my @functions = (
    [ 'change_k_basis',        'rm_fluidfittings_change_k_basis',        [qw(k1 d1 d2)] ],
    [ 'pressure_drop',         'rm_fluidfittings_pressure_drop',         [qw(k rho v)] ],
    [ 'k_from_pressure_drop',  'rm_fluidfittings_k_from_pressure_drop',  [qw(dp rho v)] ],
    [ 'bend_rounded',          'rm_fluidfittings_bend_rounded',          [qw(d rc angle fd)] ],
    [ 'bend_miter',            'rm_fluidfittings_bend_miter',            [qw(angle)] ],
    [ 'contraction_sudden',    'rm_fluidfittings_contraction_sudden',    [qw(d1 d2)] ],
    [ 'contraction_rounded',   'rm_fluidfittings_contraction_rounded',   [qw(d1 d2 rc)] ],
    [ 'contraction_conical',   'rm_fluidfittings_contraction_conical',   [qw(d1 d2 angle fd)] ],
    [ 'contraction_beveled',   'rm_fluidfittings_contraction_beveled',   [qw(d1 d2 l angle)] ],
    [ 'diffuser_conical',      'rm_fluidfittings_diffuser_conical',      [qw(d1 d2 angle fd)] ],
    [ 'diffuser_curved',       'rm_fluidfittings_diffuser_curved',       [qw(d1 d2 l)] ],
    [ 'diffuser_pipe_reducer', 'rm_fluidfittings_diffuser_pipe_reducer', [qw(d1 d2 l fd1 fd2)] ],
    [ 'entrance_sharp',        'rm_fluidfittings_entrance_sharp',        [qw()] ],
    [ 'entrance_rounded',      'rm_fluidfittings_entrance_rounded',      [qw(d rc)] ],
    [ 'entrance_angled',       'rm_fluidfittings_entrance_angled',       [qw(angle)] ],
    [ 'entrance_beveled',      'rm_fluidfittings_entrance_beveled',      [qw(d l angle)] ],
    [   'entrance_beveled_orifice', 'rm_fluidfittings_entrance_beveled_orifice', [qw(d d_o l angle)]
    ],
    [ 'entrance_distance', 'rm_fluidfittings_entrance_distance', [qw(d t)] ],
    [ 'exit_normal',       'rm_fluidfittings_exit_normal',       [qw()] ],
);

# The symbol of each function is its name with the prefix rm_fluidfittings_.
my %part3 = (
    expansion_sudden                   => [qw(d1 d2)],
    isa_1932_nozzle_coefficient        => [qw(d d_o re_d)],
    long_radius_nozzle_coefficient     => [qw(d d_o re_d)],
    venturi_nozzle_coefficient         => [qw(d d_o)],
    nozzle_expansibility               => [qw(d d_o p1 p2 kappa)],
    orifice_coefficient                => [qw(d d_o re_d taps)],
    orifice_expansibility              => [qw(d d_o p1 p2 kappa)],
    orifice_pressure_loss              => [qw(d d_o c dp)],
    orifice_loss_coefficient           => [qw(d d_o c)],
    orifice_quarter_circle_coefficient => [qw(d d_o)],
    orifice_coefficient_from_loss      => [qw(d d_o k)],
    mass_flow                          => [qw(meter d d_o dp rho mu epsilon)],
    differential_pressure              => [qw(meter d d_o qm rho mu epsilon)],
    cv_to_kv                           => [qw(cv)],
    kv_to_cv                           => [qw(kv)],
    k_to_kv                            => [qw(k d)],
    kv_to_k                            => [qw(kv d)],
    k_to_cv                            => [qw(k d)],
    cv_to_k                            => [qw(cv d)],
);

for my $base ( sort keys %part3 ) {
    push @functions, [ $base, "rm_fluidfittings_$base", $part3{$base} ];
}

for my $row (@functions) {
    my ( $base, $symbol, $args ) = @{$row};
    for my $suffix ( q{}, '_f32' ) {
        my $name = $base . $suffix;
        my $type = $suffix ? 'float' : 'double';
        my $call;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the table-generated public functions.
        *{$name} = sub {
            croak "$name expects " . scalar( @{$args} ) . ' arguments' if @_ != @{$args};
            $call //= Math::RiceMath::FluidFittings::FFI->function( $symbol . $suffix,
                $type, scalar @{$args} );
            my $detail = Math::RiceMath::FluidFittings::FFI::Detail->new;
            my $out    = 0;
            my $status = $call->call( @_, \$out, $detail->pointer );
            Math::RiceMath::FluidFittings::Error->throw( $status, $detail ) if $status;
            return $out;
        };
        push @EXPORT_OK, $name;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::FluidFittings - pipe fitting losses, valve ratings and meter flow

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::FluidFittings qw(cv_to_kv expansion_sudden pressure_drop);

    printf "Cv 10 gives Kv %.12g\n", cv_to_kv(10);
    my $k = expansion_sudden(0.05, 0.1);
    printf "Expansion K = %.12g\n", $k;
    printf "Pressure drop = %.12g Pa\n", pressure_drop($k, 1000, 2);

=head1 DESCRIPTION

This module calculates pipe fitting loss coefficients, pressure losses, valve
ratings and flow through differential pressure meters. It calls the verified
Rust core through the C<ricemath-fluid-fittings-capi> C shared library with
L<FFI::Platypus>. There is no Perl formula code.

The 38 calculations each have a double precision form and a single precision
C<_f32> twin. Each call returns one Perl numeric scalar. Domain checks come
from the Rust core. The caller must also check the validity of the correlation.

=head1 INSTALLATION

Use Perl 5.20 or later and L<FFI::Platypus> 2.00 or later.
Install the prebuilt C<ricemath-fluid-fittings-capi> shared library from
L<https://github.com/ricemath/ricemath-fluid-fittings/releases>.
Set C<RICEMATH_FLUIDFITTINGS_LIB> to its full file path when needed.
Then install the Perl module:

    cpanm Math::RiceMath::FluidFittings

The file is C<libricemath_fluid_fittings_capi.so> on Linux,
C<libricemath_fluid_fittings_capi.dylib> on macOS, or
C<ricemath_fluid_fittings_capi.dll> on Windows.
The old variable C<RICEMATH_FLUID_FITTINGS_LIB> also works.
The first variable takes precedence when both are set.
Without an explicit path, the loader searches Alien::RiceMath, Perl share
folders, FFI::CheckLib, system paths and the repository release folder.

=head1 EXPORTS

Nothing is exported by default. All public functions are in C<@EXPORT_OK>.
Name each function that you need:

    use Math::RiceMath::FluidFittings qw(cv_to_kv pressure_drop_f32);

=head1 FUNCTIONS

Arguments are positional. The headings give the call forms for both precisions.
The same input rules apply to each twin. All numeric inputs must be finite.
Fitting lengths use one consistent unit. Valve conversions and meter flow
calculations use metres. Angles use degrees. K, Reynolds number, friction
factor, discharge coefficient and expansibility have no unit.

Each example assumes that you imported the named function. Use its C<_f32>
twin in the same way for single precision. All functions can throw a plain
Carp message for a wrong argument count, or C<LibraryNotFound> if the C library
is absent. Native error names below are in
C<Math::RiceMath::FluidFittings::Error::>. See L</ERRORS> for their fields.
Correlation validity ranges are not checked. The accuracy bounds measure the
formulas, not their agreement with a real pipe.

=head2 cv_to_kv(cv) / cv_to_kv_f32(cv)

Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

Inputs: C<cv>: US flow coefficient (US gallons per minute at 1 psi); more than 0.

Returns: The metric flow coefficient Kv, in cubic metres per hour at 1 bar.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = cv_to_kv(10) = %.12g\n", cv_to_kv(10);

=head2 kv_to_cv(kv) / kv_to_cv_f32(kv)

Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

Inputs: C<kv>: metric flow coefficient (cubic metres per hour at 1 bar); more than 0.

Returns: The US flow coefficient Cv.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = kv_to_cv(10) = %.12g\n", kv_to_cv(10);

=head2 k_to_kv(k, d) / k_to_kv_f32(k, d)

Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

Inputs: C<k>: loss coefficient (no unit); more than 0. C<d>: inside diameter of the pipe (metres); more than 0.

Returns: The metric flow coefficient Kv.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = k_to_kv(2, 0.1) = %.12g\n", k_to_kv(2, 0.1);

=head2 kv_to_k(kv, d) / kv_to_k_f32(kv, d)

Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

Inputs: C<kv>: metric flow coefficient (cubic metres per hour at 1 bar); more than 0. C<d>: inside diameter of the pipe (metres); more than 0.

Returns: The loss coefficient K (no unit).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = kv_to_k(50, 0.1) = %.12g\n", kv_to_k(50, 0.1);

=head2 k_to_cv(k, d) / k_to_cv_f32(k, d)

Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

Inputs: C<k>: loss coefficient (no unit); more than 0. C<d>: inside diameter of the pipe (metres); more than 0.

Returns: The US flow coefficient Cv.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = k_to_cv(2, 0.1) = %.12g\n", k_to_cv(2, 0.1);

=head2 cv_to_k(cv, d) / cv_to_k_f32(cv, d)

Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

Inputs: C<cv>: US flow coefficient (US gallons per minute at 1 psi); more than 0. C<d>: inside diameter of the pipe (metres); more than 0.

Returns: The loss coefficient K (no unit).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = cv_to_k(50, 0.1) = %.12g\n", cv_to_k(50, 0.1);

=head2 change_k_basis(k1, d1, d2) / change_k_basis_f32(k1, d1, d2)

Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

Inputs: C<k1>: loss coefficient for the old pipe (no unit); 0 or more. C<d1>: old pipe diameter (any one length unit); more than 0. C<d2>: new pipe diameter (same unit); more than 0.

Returns: The loss coefficient K for the new pipe (no unit).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = change_k_basis(0.5, 0.05, 0.1) = %.12g\n", change_k_basis(0.5, 0.05, 0.1);

=head2 pressure_drop(k, rho, v) / pressure_drop_f32(k, rho, v)

Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

Inputs: C<k>: loss coefficient (no unit); 0 or more. C<rho>: fluid density (kg/m^3); more than 0. C<v>: fluid speed in the pipe (m/s); any finite number.

Returns: The pressure drop in pascals (Pa).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = pressure_drop(2, 1000, 3) = %.12g\n", pressure_drop(2, 1000, 3);

=head2 k_from_pressure_drop(dp, rho, v) / k_from_pressure_drop_f32(dp, rho, v)

Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

Inputs: C<dp>: measured pressure drop (Pa); 0 or more. C<rho>: fluid density (kg/m^3); more than 0. C<v>: fluid speed (m/s); not 0.

Returns: The loss coefficient K (no unit).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = k_from_pressure_drop(9000, 1000, 3) = %.12g\n", k_from_pressure_drop(9000, 1000, 3);

=head2 expansion_sudden(d1, d2) / expansion_sudden_f32(d1, d2)

Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

Inputs: C<d1>: small pipe diameter (any one length unit); more than 0. C<d2>: large pipe diameter (same unit); more than 0 and not less than C<d1>.

Returns: The loss coefficient K (no unit), for the speed in the small pipe.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = expansion_sudden(0.05, 0.1) = %.12g\n", expansion_sudden(0.05, 0.1);

=head2 contraction_sudden(d1, d2) / contraction_sudden_f32(d1, d2)

Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

Inputs: C<d1>: large pipe diameter (any one length unit); more than 0. C<d2>: small pipe diameter (same unit); more than 0 and not more than C<d1>.

Returns: The loss coefficient K (no unit), for the speed in the small pipe.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = contraction_sudden(0.1, 0.05) = %.12g\n", contraction_sudden(0.1, 0.05);

=head2 contraction_rounded(d1, d2, rc) / contraction_rounded_f32(d1, d2, rc)

Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

Inputs: C<d1>: large pipe diameter (any one length unit); more than 0. C<d2>: small pipe diameter (same unit); more than 0 and not more than C<d1>. C<rc>: radius of the rounded edge (same unit); from 0 to C<d2>.

Returns: The loss coefficient K (no unit), for the speed in the small pipe.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = contraction_rounded(0.1, 0.05, 0.01) = %.12g\n", contraction_rounded(0.1, 0.05, 0.01);

=head2 contraction_conical(d1, d2, angle, fd) / contraction_conical_f32(d1, d2, angle, fd)

Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

Inputs: C<d1>: large pipe diameter (any one length unit); more than 0. C<d2>: small pipe diameter (same unit); more than 0 and not more than C<d1>. C<angle>: full angle of the cone (degrees); more than 0 and up to 180. C<fd>: Darcy friction factor that you give (no unit); 0 or more.

Returns: The loss coefficient K (no unit), for the speed in the small pipe.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = contraction_conical(0.1, 0.05, 30, 0.02) = %.12g\n", contraction_conical(0.1, 0.05, 30, 0.02);

=head2 contraction_beveled(d1, d2, l, angle) / contraction_beveled_f32(d1, d2, l, angle)

Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

Inputs: C<d1>: large pipe diameter (any one length unit); more than 0. C<d2>: small pipe diameter (same unit); more than 0 and not more than C<d1>. C<l>: length of the bevel (same unit); 0 or more. C<angle>: full angle of the bevel (degrees); more than 0 and below 180.

Returns: The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when C<d1> equals C<d2>.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = contraction_beveled(0.1, 0.05, 0.02, 30) = %.12g\n", contraction_beveled(0.1, 0.05, 0.02, 30);

=head2 diffuser_conical(d1, d2, angle, fd) / diffuser_conical_f32(d1, d2, angle, fd)

Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

Inputs: C<d1>: small pipe diameter (any one length unit); more than 0. C<d2>: large pipe diameter (same unit); more than 0 and not less than C<d1>. C<angle>: full angle of the cone (degrees); more than 0 and up to 180. C<fd>: Darcy friction factor that you give (no unit); 0 or more.

Returns: The loss coefficient K (no unit), for the speed in the small pipe.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = diffuser_conical(0.05, 0.1, 10, 0.02) = %.12g\n", diffuser_conical(0.05, 0.1, 10, 0.02);

=head2 diffuser_curved(d1, d2, l) / diffuser_curved_f32(d1, d2, l)

Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

Inputs: C<d1>: small pipe diameter (any one length unit); more than 0. C<d2>: large pipe diameter (same unit); more than 0 and not less than C<d1>. C<l>: length of the widening (same unit); 0 or more.

Returns: The loss coefficient K (no unit), for the speed in the small pipe.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = diffuser_curved(0.05, 0.1, 0.3) = %.12g\n", diffuser_curved(0.05, 0.1, 0.3);

=head2 diffuser_pipe_reducer(d1, d2, l, fd1, fd2) / diffuser_pipe_reducer_f32(d1, d2, l, fd1, fd2)

Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

Inputs: C<d1>: small pipe diameter (any one length unit); more than 0. C<d2>: large pipe diameter (same unit); more than C<d1>. C<l>: length of the reducer (same unit); more than 0. C<fd1>: Darcy friction factor at the small end (no unit); 0 or more. C<fd2>: Darcy friction factor at the large end (no unit); 0 or more.

Returns: The loss coefficient K (no unit), for the speed in the small pipe.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = diffuser_pipe_reducer(0.05, 0.1, 0.3, 0.02, 0.02) = %.12g\n", diffuser_pipe_reducer(0.05, 0.1, 0.3, 0.02, 0.02);

=head2 entrance_sharp() / entrance_sharp_f32()

Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

Inputs: None.

Returns: The loss coefficient K (no unit). It is 0.5.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = entrance_sharp() = %.12g\n", entrance_sharp();

=head2 entrance_rounded(d, rc) / entrance_rounded_f32(d, rc)

Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

Inputs: C<d>: pipe diameter (any one length unit); more than 0. C<rc>: radius of the rounded edge (same unit); 0 or more; a radius larger than C<d> gives the value 0.03.

Returns: The loss coefficient K (no unit).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = entrance_rounded(0.1, 0.02) = %.12g\n", entrance_rounded(0.1, 0.02);

=head2 entrance_angled(angle) / entrance_angled_f32(angle)

Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

Inputs: C<angle>: angle of the cut (degrees); more than 0 and up to 90.

Returns: The loss coefficient K (no unit).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = entrance_angled(30) = %.12g\n", entrance_angled(30);

=head2 entrance_beveled(d, l, angle) / entrance_beveled_f32(d, l, angle)

Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

Inputs: C<d>: pipe diameter (any one length unit); more than 0. C<l>: length of the bevel (same unit); 0 or more. C<angle>: angle of the bevel (degrees); from 0 to 90.

Returns: The loss coefficient K (no unit).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = entrance_beveled(0.1, 0.02, 30) = %.12g\n", entrance_beveled(0.1, 0.02, 30);

=head2 entrance_beveled_orifice(d, d_o, l, angle) / entrance_beveled_orifice_f32(d, d_o, l, angle)

Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

Inputs: C<d>: pipe diameter (any one length unit); more than 0. C<d_o>: hole diameter (same unit); more than 0 and not more than C<d>. C<l>: length of the bevel (same unit); 0 or more. C<angle>: angle of the bevel (degrees); from 0 to 90.

Returns: The loss coefficient K (no unit).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = entrance_beveled_orifice(0.1, 0.05, 0.02, 30) = %.12g\n", entrance_beveled_orifice(0.1, 0.05, 0.02, 30);

=head2 entrance_distance(d, t) / entrance_distance_f32(d, t)

Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

Inputs: C<d>: pipe diameter (any one length unit); more than 0. C<t>: distance that the pipe sticks into the tank (same unit); 0 or more.

Returns: The loss coefficient K (no unit).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = entrance_distance(0.1, 0.01) = %.12g\n", entrance_distance(0.1, 0.01);

=head2 exit_normal() / exit_normal_f32()

Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

Inputs: None.

Returns: The loss coefficient K (no unit). It is 1.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = exit_normal() = %.12g\n", exit_normal();

=head2 bend_rounded(d, rc, angle, fd) / bend_rounded_f32(d, rc, angle, fd)

Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

Inputs: C<d>: pipe diameter (any one length unit); more than 0. C<rc>: radius of the bend (same unit); more than 0. C<angle>: turn angle of the bend (degrees); more than 0 and up to 180. C<fd>: Darcy friction factor that you give (no unit); 0 or more.

Returns: The loss coefficient K (no unit).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = bend_rounded(0.1, 0.15, 90, 0.02) = %.12g\n", bend_rounded(0.1, 0.15, 90, 0.02);

=head2 bend_miter(angle) / bend_miter_f32(angle)

Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

Inputs: C<angle>: turn angle of the bend (degrees); more than 0 and up to 180.

Returns: The loss coefficient K (no unit).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = bend_miter(90) = %.12g\n", bend_miter(90);

=head2 orifice_coefficient(d, d_o, re_d, taps) / orifice_coefficient_f32(d, d_o, re_d, taps)

Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

Inputs: C<d>: pipe diameter (metres); more than 0. C<d_o>: hole diameter (metres); more than 0 and less than C<d>. C<re_d>: Reynolds number of the pipe flow (no unit); more than 0. C<taps>: where the pressure taps are (none); 0 (corner), 1 (flange) or 2 (D and D/2).

Returns: The discharge coefficient (no unit).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = orifice_coefficient(0.1, 0.05, 100000, 0) = %.12g\n", orifice_coefficient(0.1, 0.05, 100000, 0);

=head2 orifice_expansibility(d, d_o, p1, p2, kappa) / orifice_expansibility_f32(d, d_o, p1, p2, kappa)

Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

Inputs: C<d>: pipe diameter (any one length unit); more than 0. C<d_o>: hole diameter (same unit); more than 0 and not more than C<d>. C<p1>: pressure before the plate (any one pressure unit); more than 0. C<p2>: pressure after the plate (same unit); more than 0 and not more than C<p1>. C<kappa>: isentropic exponent of the gas (no unit); more than 0.

Returns: The expansibility factor (no unit).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = orifice_expansibility(0.1, 0.05, 200000, 190000, 1.4) = %.12g\n", orifice_expansibility(0.1, 0.05, 200000, 190000, 1.4);

=head2 orifice_pressure_loss(d, d_o, c, dp) / orifice_pressure_loss_f32(d, d_o, c, dp)

Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

Inputs: C<d>: pipe diameter (metres); more than 0. C<d_o>: hole diameter (metres); more than 0 and not more than C<d>. C<c>: discharge coefficient (no unit); more than 0. C<dp>: measured pressure difference (Pa); 0 or more.

Returns: The permanent pressure loss in pascals (Pa).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = orifice_pressure_loss(0.1, 0.05, 0.6, 5000) = %.12g\n", orifice_pressure_loss(0.1, 0.05, 0.6, 5000);

=head2 orifice_loss_coefficient(d, d_o, c) / orifice_loss_coefficient_f32(d, d_o, c)

Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

Inputs: C<d>: pipe diameter (any one length unit); more than 0. C<d_o>: hole diameter (same unit); more than 0 and not more than C<d>. C<c>: discharge coefficient (no unit); more than 0.

Returns: The loss coefficient K (no unit), for the speed in the pipe.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = orifice_loss_coefficient(0.1, 0.05, 0.6) = %.12g\n", orifice_loss_coefficient(0.1, 0.05, 0.6);

=head2 orifice_quarter_circle_coefficient(d, d_o) / orifice_quarter_circle_coefficient_f32(d, d_o)

Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

Inputs: C<d>: pipe diameter (metres); more than 0. C<d_o>: hole diameter (metres); more than 0 and less than C<d>.

Returns: The discharge coefficient (no unit). The function does not check the range of use.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = orifice_quarter_circle_coefficient(0.1, 0.05) = %.12g\n", orifice_quarter_circle_coefficient(0.1, 0.05);

=head2 orifice_coefficient_from_loss(d, d_o, k) / orifice_coefficient_from_loss_f32(d, d_o, k)

Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of C<orifice_loss_coefficient>.

Inputs: C<d>: pipe diameter (any one length unit); more than 0. C<d_o>: hole diameter (same unit); more than 0 and less than C<d>. C<k>: loss coefficient (no unit); more than 0.

Returns: The discharge coefficient (no unit).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = orifice_coefficient_from_loss(0.1, 0.05, 10) = %.12g\n", orifice_coefficient_from_loss(0.1, 0.05, 10);

=head2 isa_1932_nozzle_coefficient(d, d_o, re_d) / isa_1932_nozzle_coefficient_f32(d, d_o, re_d)

Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

Inputs: C<d>: pipe diameter (any one length unit); more than 0. C<d_o>: throat diameter (same unit); more than 0 and not more than C<d>. C<re_d>: Reynolds number of the pipe flow (no unit); more than 0.

Returns: The discharge coefficient (no unit). The function does not check the range of use of the standard.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = isa_1932_nozzle_coefficient(0.1, 0.05, 100000) = %.12g\n", isa_1932_nozzle_coefficient(0.1, 0.05, 100000);

=head2 long_radius_nozzle_coefficient(d, d_o, re_d) / long_radius_nozzle_coefficient_f32(d, d_o, re_d)

Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

Inputs: C<d>: pipe diameter (any one length unit); more than 0. C<d_o>: throat diameter (same unit); more than 0 and not more than C<d>. C<re_d>: Reynolds number of the pipe flow (no unit); more than 0.

Returns: The discharge coefficient (no unit). The function does not check the range of use of the standard.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = long_radius_nozzle_coefficient(0.1, 0.05, 100000) = %.12g\n", long_radius_nozzle_coefficient(0.1, 0.05, 100000);

=head2 venturi_nozzle_coefficient(d, d_o) / venturi_nozzle_coefficient_f32(d, d_o)

Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

Inputs: C<d>: pipe diameter (any one length unit); more than 0. C<d_o>: throat diameter (same unit); more than 0 and less than C<d>.

Returns: The discharge coefficient (no unit). The function does not check the range of use of the standard.

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = venturi_nozzle_coefficient(0.1, 0.05) = %.12g\n", venturi_nozzle_coefficient(0.1, 0.05);

=head2 nozzle_expansibility(d, d_o, p1, p2, kappa) / nozzle_expansibility_f32(d, d_o, p1, p2, kappa)

Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

Inputs: C<d>: pipe diameter (any one length unit); more than 0. C<d_o>: throat diameter (same unit); more than 0 and less than C<d>. C<p1>: pressure before the nozzle (any one pressure unit); more than 0. C<p2>: pressure after the nozzle (same unit); more than 0 and not more than C<p1>. C<kappa>: isentropic exponent of the gas (no unit); more than 1.

Returns: The expansibility factor (no unit).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = nozzle_expansibility(0.1, 0.05, 200000, 190000, 1.4) = %.12g\n", nozzle_expansibility(0.1, 0.05, 200000, 190000, 1.4);

=head2 mass_flow(meter, d, d_o, dp, rho, mu, epsilon) / mass_flow_f32(meter, d, d_o, dp, rho, mu, epsilon)

Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. Use it to read a flow from a meter gauge.

Inputs: C<meter>: the kind of meter (none); 0, 1 or 2 (orifice: corner, flange, D and D/2 taps), 3 (ISA 1932 nozzle), 4 (long radius nozzle) or 5 (venturi nozzle). C<d>: pipe diameter (metres); more than 0. C<d_o>: throat or hole diameter (metres); more than 0 and less than C<d>. C<dp>: measured pressure difference (Pa); more than 0. C<rho>: fluid density before the meter (kg/m^3); more than 0. C<mu>: dynamic viscosity (Pa s); more than 0. C<epsilon>: expansion factor (no unit); more than 0 and up to 1 (use 1 for a liquid).

Returns: The mass flow in kilograms per second (kg/s).

Errors: C<InvalidInput>, C<NoConvergence>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision. NoConvergence means the solution did not settle in 100 steps.

    my $value = mass_flow(0, 0.1, 0.05, 100, 1000, 0.001, 1) = %.12g\n", mass_flow(0, 0.1, 0.05, 100, 1000, 0.001, 1);

=head2 differential_pressure(meter, d, d_o, qm, rho, mu, epsilon) / differential_pressure_f32(meter, d, d_o, qm, rho, mu, epsilon)

Tells you the pressure difference that a meter shows for a given flow. Use it to check what a gauge must read.

Inputs: C<meter>: the kind of meter (none); 0, 1 or 2 (orifice: corner, flange, D and D/2 taps), 3 (ISA 1932 nozzle), 4 (long radius nozzle) or 5 (venturi nozzle). C<d>: pipe diameter (metres); more than 0. C<d_o>: throat or hole diameter (metres); more than 0 and less than C<d>. C<qm>: mass flow (kg/s); more than 0. C<rho>: fluid density before the meter (kg/m^3); more than 0. C<mu>: dynamic viscosity (Pa s); more than 0. C<epsilon>: expansion factor (no unit); more than 0 and up to 1 (use 1 for a liquid).

Returns: The pressure difference in pascals (Pa).

Errors: C<InvalidInput>, C<NoValue>. InvalidInput means an input breaks the rules above. NoValue means the result is not finite in the chosen precision.

    my $value = differential_pressure(0, 0.1, 0.05, 0.5, 1000, 0.001, 1) = %.12g\n", differential_pressure(0, 0.1, 0.05, 0.5, 1000, 0.001, 1);

=head1 ERRORS

Catch a failed call with C<eval>. Copy C<$@> at once. Test C<ref> and C<isa>
before you call an error method. A wrong number of arguments throws a plain
Carp message. Native errors inherit from L<Math::RiceMath::FluidFittings::Error>.
String conversion returns the C<message>.

=over 4

=item C<Math::RiceMath::FluidFittings::Error::InvalidInput>

An input is not finite or breaks a domain rule. C<field> names the input.

=item C<Math::RiceMath::FluidFittings::Error::NoValue>

The result is not finite in the chosen precision.

=item C<Math::RiceMath::FluidFittings::Error::NoConvergence>

The mass flow iteration did not settle in 100 steps.

=item C<Math::RiceMath::FluidFittings::Error::NullPointer>

The C library received a null output pointer.

=item C<Math::RiceMath::FluidFittings::Error::Panic>

The native call panicked.

=item C<Math::RiceMath::FluidFittings::Error::UnknownError>

The native status is unknown.

=item C<Math::RiceMath::FluidFittings::Error::LibraryNotFound>

The shared library file was not found. C<message> gives the path information.
This error has no other detail.

=back

Error fields are read through methods with the same names:
C<status> is the status number. C<kind> and C<kind_name> give the error kind
as a number and name. C<position> is the input position from zero, or C<undef>
when no input is meant. C<field> names the input. C<reason> explains the fault.
C<message> gives the full text. C<expected>, C<found>, C<index>,
C<expected_value> and C<found_value> give extra detail. Each is C<undef> when
the call sets no corresponding detail bit. Each call owns its detail.
A later call does not change an earlier error.

=head1 NUMBER TYPES AND ACCURACY

The plain function name computes in C<float64> (double precision).
The C<_f32> twin converts inputs to C<float32>, computes in single precision
and returns that value as a Perl numeric scalar. FFI::Platypus converts Perl
arguments to the C types. This interface does not provide arbitrary precision
integer or decimal string arithmetic.

C<taps> and C<meter> use integer C selectors in both precisions. Supply whole
numbers. C<taps> is 0 (corner), 1 (flange), or 2 (D and D/2).
C<meter> is 0, 1 or 2 for those orifice taps, 3 for an ISA 1932 nozzle,
4 for a long radius nozzle, or 5 for a venturi nozzle.

Results have the same bits as the Rust results because the module calls the
same code. Checks use a 60-digit calculation and a second 100-digit calculation.
They cover 2,905 float64 rows and 2,857 float32 rows, with 445 error rows each.
The largest error is 27.98 for float64 and 17.93 for float32, in units of machine
epsilon times the result scale. Each function has its own fixture bound.
These bounds describe computation against the formulas. They do not state the
accuracy of the formulas for a real pipe. See the full accuracy notes in
L<https://github.com/ricemath/ricemath-fluid-fittings/blob/HEAD/docs/perl.md>.

=head1 SEE ALSO

L<Math::RiceMath::FluidFittings::Error>,
L<Math::RiceMath::FluidFittings::FFI>, L<Math::RiceMath>,
L<https://github.com/ricemath/ricemath-fluid-fittings/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>.

=head1 SUPPORT

Report problems at
L<https://github.com/ricemath/ricemath-fluid-fittings/issues>.
Read the CPAN documentation at
L<https://metacpan.org/pod/Math::RiceMath::FluidFittings>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice.
Licensed under MIT OR Apache-2.0, at your option.
See L<https://justanyone.com>.

=cut
