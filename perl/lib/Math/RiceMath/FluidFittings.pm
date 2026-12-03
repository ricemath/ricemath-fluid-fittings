package Math::RiceMath::FluidFittings;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::FluidFittings - fluid fittings loss functions over the C library

=head1 SYNOPSIS

    use Math::RiceMath::FluidFittings ();
    print "version $Math::RiceMath::FluidFittings::VERSION\n";

=head1 DESCRIPTION

This module binds the C library of the ricemath-fluid-fittings crate with
L<FFI::Platypus>. This first part holds the dist only; later parts add the
functions to C<@EXPORT_OK>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
