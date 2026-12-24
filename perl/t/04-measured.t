package main;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::FluidFittings qw(change_k_basis change_k_basis_f32);

my $lib = eval {
    require Math::RiceMath::FluidFittings::FFI;
    Math::RiceMath::FluidFittings::FFI->library;
};
plan skip_all => 'the C library is not installed' if !defined $lib;

# Given plain arguments, when called, then the result is a plain number.
my $plain = change_k_basis( 0.5, 0.025, 0.05 );
ok( !ref $plain, 'plain call returns a number' );

# Given a record and plain numbers, when called, then value equals the plain call.
my $r = change_k_basis( { value => 0.5, std_dev => 0.05 }, { value => 0.025, std_dev => 0.0005 },
    0.05 );
is( $r->{value},                $plain, 'value matches the plain result' );
is( scalar @{ $r->{gradient} }, 3,      'one gradient number for each input' );
ok( abs( $r->{std_dev} - 1.024 ) < 0.001, 'std_dev' );

# Given only exact inputs inside records, when called, then std_dev is zero.
my $e = change_k_basis( { value => 0.5, std_dev => 0 }, 0.025, 0.05 );
is( $e->{std_dev}, 0, 'zero deviation' );

# Given a negative std_dev, when called, then the error names std_dev.
my $ok = eval { change_k_basis( { value => 0.5, std_dev => -1 }, 0.025, 0.05 ); 1 };
ok( !$ok && "$@" =~ /std_dev/xms, 'bad std_dev is named' );

# Given a blessed object, when called, then the error explains the correlation loss.
my $obj = bless {}, 'Math::RiceMath::Uncertain';
$ok = eval { change_k_basis( $obj, 0.025, 0.05 ); 1 };
ok( !$ok && "$@" =~ /correlation/xms, 'correlation loss' );

# Given a record for a float32 twin, when called, then it is refused.
$ok = eval { change_k_basis_f32( { value => 0.5, std_dev => 0.1 }, 0.025, 0.05 ); 1 };
ok( !$ok, 'f32 twin refuses records' );

done_testing;
1;
