package Replay;
use strict;
use warnings;
use Carp                                 qw(croak);
use Scalar::Util                         qw(blessed);
use Math::RiceMath::FluidFittings        ();
use Math::RiceMath::FluidFittings::Error ();

# Native function-number order; selector positions are zero based.
my @names = qw(
    cv_to_kv kv_to_cv k_to_kv kv_to_k k_to_cv cv_to_k
    change_k_basis pressure_drop k_from_pressure_drop expansion_sudden
    entrance_sharp exit_normal entrance_rounded entrance_angled entrance_beveled
    entrance_distance contraction_sudden contraction_rounded contraction_conical
    diffuser_conical bend_rounded bend_miter orifice_expansibility
    orifice_pressure_loss orifice_loss_coefficient isa_1932_nozzle_coefficient
    long_radius_nozzle_coefficient venturi_nozzle_coefficient nozzle_expansibility
    orifice_coefficient mass_flow differential_pressure contraction_beveled
    diffuser_curved diffuser_pipe_reducer entrance_beveled_orifice
    orifice_quarter_circle_coefficient orifice_coefficient_from_loss
);
my %integer_positions = (
    orifice_coefficient   => [3],
    mass_flow             => [0],
    differential_pressure => [0],
);
my %functions = map {
    my $name = $_;
    $name => {
        f64      => Math::RiceMath::FluidFittings->can($name),
        f32      => Math::RiceMath::FluidFittings->can("${name}_f32"),
        integers => $integer_positions{$name} // [],
    }
} @names;

sub function_names { return @names }

# Hex is decoded through integer packs, without lossy decimal conversion.
sub from_bits {
    my ($bits) = @_;
    croak "Invalid f64 bits: $bits" if $bits !~ /\A[0-9a-f]{16}\z/xms;
    return unpack 'd<', pack 'Q<', unpack 'Q>', pack 'H*', $bits;
}

sub to_bits {
    my ($value) = @_;
    return sprintf '%016x', unpack 'Q<', pack 'd<', $value;
}

sub from_f32_bits {
    my ($bits) = @_;
    croak "Invalid f32 bits: $bits" if $bits !~ /\A[0-9a-f]{8}\z/xms;
    return unpack 'f<', pack 'L<', unpack 'L>', pack 'H*', $bits;
}

sub to_f32_bits {
    my ($value) = @_;
    return sprintf '%08x', unpack 'L<', pack 'f<', $value;
}

sub decode_line {
    my ($line) = @_;
    my @fields = split /\t/xms, $line, -1;
    croak "Malformed replay line: $line" if @fields != 8 || $fields[0] ne 'R';
    my ( undef, $precision, $number, $case, $arguments, $results, $status, $detail ) = @fields;
    croak "Invalid precision: $precision" if $precision ne 'f64' && $precision ne 'f32';
    croak "Unmapped function: $number"    if $number !~ /\A\d+\z/xms || $number >= @names;
    croak "Invalid status: $status"       if $status !~ /\A\d+\z/xms;
    croak "Invalid results: $results"
        if $results ne '-' && $results !~ /\A[0-9a-f]{16}(?:,[0-9a-f]{16})*\z/xms;
    croak 'Missing case or detail field' if !length $case || !length $detail;
    my @arguments = $arguments eq '-' ? () : map { from_bits($_) } split /,/xms, $arguments, -1;
    return {
        precision => $precision,
        name      => $names[$number],
        case      => $case,
        arguments => \@arguments,
        results   => $results,
        status    => 0 + $status,
        detail    => $detail,
    };
}

sub read_rows {
    my $path = $ENV{RICEMATH_FLUID_FITTINGS_RESULTS};
    croak 'RICEMATH_FLUID_FITTINGS_RESULTS must name the Rust fixture_results.tsv file'
        if !defined $path || !length $path;
    open my $fh, '<', $path or croak "RICEMATH_FLUID_FITTINGS_RESULTS ($path): $!";
    my @lines = <$fh>;
    close $fh or croak "RICEMATH_FLUID_FITTINGS_RESULTS ($path): $!";
    chomp @lines;
    my $end = pop @lines // q{};
    croak "Missing END <count>: $end" if $end !~ /\AEND (\d+)\z/xms;
    my $declared = 0 + $1;
    return ( [ map { decode_line($_) } @lines ], $declared );
}

sub compare_call {
    my ($row)     = @_;
    my $entry     = $functions{ $row->{name} };
    my @arguments = @{ $row->{arguments} };
    $arguments[$_] = int $arguments[$_] for @{ $entry->{integers} };
    my ( $status, $results, $detail ) = ( 0, '-', '-' );
    my $ok = eval {
        my $value = $entry->{ $row->{precision} }->(@arguments);

        # Rust serializes f32 results after widening to f64.
        $results = to_bits($value);
        1;
    };
    if ( !$ok ) {
        my $error = $@;
        croak $error if !blessed($error) || !$error->isa('Math::RiceMath::FluidFittings::Error');
        $status = $error->status;
        $detail = $error->field || '-';
    }
    return if $status == $row->{status} && $results eq $row->{results} && $detail eq $row->{detail};
    return "$row->{case} $row->{precision} $row->{name}: "
        . "Rust $row->{status} $row->{results} $row->{detail}; Perl $status $results $detail";
}

1;
