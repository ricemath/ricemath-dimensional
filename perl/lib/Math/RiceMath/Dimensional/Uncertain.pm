package Math::RiceMath::Dimensional::Uncertain;

use 5.020;
use strict;
use warnings;
use Carp         qw(carp);
use Scalar::Util qw(blessed);
use POSIX        qw(frexp ldexp isfinite);
use Math::RiceMath::Dimensional::Error;

our $VERSION = 'v0.1.2';

my $E = 'Math::RiceMath::Dimensional::Error';

# Powers are twice the mathematical exponents, as in the Rust crate (half powers of a root).
sub powers {
    my ( $factors, $count ) = @_;
    my ( $num, $den, $root ) = @{$factors};
    my @power = (0) x $count;
    $power[$_] += 1 for @{$num};
    $power[$_] -= 1 for @{$den};
    return $root ? @power : map { 2 * $_ } @power;
}

# The scaled monomial of the Rust crate: one factor at a time, no intermediate overflow.
sub _monomial {
    my ( $values, $powers, $coefficient ) = @_;
    my ( $mantissa, $exponent ) = ( $coefficient, 0 );
    for my $i ( 0 .. $#{$values} ) {
        my ( $x, $p ) = ( $values->[$i], $powers->[$i] );
        next     if $p == 0;
        return 0 if $x == 0 && $p > 0;
        my ( $fraction, $binary ) = frexp($x);
        $mantissa *= abs($fraction)**( $p / 2 );
        $mantissa = -$mantissa if $x < 0 && $p % 4 != 0;
        my ( $f, $shift ) = frexp($mantissa);
        $mantissa = $f;
        $exponent += $binary * $p + 2 * $shift;
    }
    $mantissa *= sqrt 2 if $exponent % 2 != 0;
    return ldexp( $mantissa, int( ( $exponent - ( $exponent % 2 ) ) / 2 ) );
}

# Seam step s against the largest side deviation u: smooth, corner (s <= 0.01 u) or jump.
sub seam_class {
    my ( $u, $s ) = @_;
    return 'smooth' if $s == 0;
    return $s <= 0.01 * $u ? 'corner' : 'jump';
}

# Scale of the winning gradient at a corner, (u + s) / u; finite when u and s are zero.
sub corner_scale {
    my ( $u, $s ) = @_;
    return $u > 0 ? ( $u + $s ) / $u : 1;
}

sub _split {
    my ( $names, $values ) = @_;
    my ( @nominal, @sd );
    for my $i ( 0 .. $#{$values} ) {
        my $x = $values->[$i];
        if ( !ref $x ) { push @nominal, $x; push @sd, 0; next }
        if ( blessed($x) || ref $x ne 'HASH' ) {
            ( $E . '::BadCorrelation' )->throw(
                name   => $names->[$i],
                reason => 'a RiceMath Uncertain object would lose its correlations; '
                    . 'pass a { value, std_dev } record or use the gradient'
            );
        }
        if ( !defined $x->{value} || !defined $x->{std_dev} ) {
            ( $E . '::InvalidInput' )->throw(
                name   => $names->[$i],
                reason => 'a record needs value and std_dev'
            );
        }
        push @nominal, $x->{value};
        push @sd,      $x->{std_dev};
    }
    return \@nominal, \@sd;
}

sub _check_sd {
    my ( $names, $sd ) = @_;
    for my $i ( 0 .. $#{$sd} ) {
        my $u = $sd->[$i];
        ( $E . '::BadStdDev' )->throw( name => $names->[$i] )
            if !isfinite($u) || $u < 0;
    }
    return;
}

# Gradient, deviation and warning for one nominal point; nominal value from the plain call.
sub measured {
    my ( $plain, $rules, $names_text, $values, $factors ) = @_;
    my @names = split q{ }, $names_text;
    my ( $nominal, $sd ) = _split( \@names, $values );
    my $value = $plain->( $rules, $names_text, $nominal, $factors );
    _check_sd( \@names, $sd );
    my @power = powers( $factors, scalar @names );
    my ( @gradient, %unavailable, @weight, $warning );
    my $std_dev_reason;

    for my $i ( 0 .. $#names ) {
        my ( $x, $u, $rule ) = ( $nominal->[$i], $sd->[$i], substr $rules, $i, 1 );
        my $close = $u > 0 && abs($x) / 2 <= $u;
        if ( $close && $rule eq 'Z' ) {
            $std_dev_reason //= "$names[$i]: uncertainty crosses the excluded zero pole";
        }
        $warning //= $names[$i] if $close && $rule ne 'F' && $rule ne 'Z';
        my @p           = @power;
        my $coefficient = $p[$i] / 2;
        $p[$i] -= 2;
        my $slope = _monomial( $nominal, \@p, $coefficient );
        if ( !isfinite($slope) ) {
            $unavailable{"gradient[$i]"} = $names[$i];
            $gradient[$i] = undef;
            $std_dev_reason //= $names[$i] if $u > 0;
            push @weight, 0;
            next;
        }
        $gradient[$i] = $slope;
        my $w = $slope * $u;
        if ( !isfinite($w) ) {
            $std_dev_reason //= 'standard deviation exceeds the finite range';
            $w = 0;
        }
        push @weight, $w;
    }
    my $std_dev;
    if ( defined $std_dev_reason ) {
        $unavailable{std_dev} = $std_dev_reason;
    }
    else {
        my $scale = 0;
        for my $w (@weight) { $scale = abs $w if abs $w > $scale }
        my $sum = 0;
        $sum += ( $_ / $scale )**2 for $scale > 0 ? @weight : ();
        $std_dev = sqrt($sum) * $scale;
        if ( !isfinite($std_dev) ) {
            $std_dev = undef;
            $unavailable{std_dev} = 'standard deviation exceeds the finite range';
        }
    }
    carp "near_limit: $warning" if defined $warning;
    return {
        value       => $value,
        std_dev     => $std_dev,
        gradient    => \@gradient,
        warning     => defined $warning ? "near_limit: $warning" : undef,
        unavailable => \%unavailable,
    };
}

1;

__END__
=head1 NAME

Math::RiceMath::Dimensional::Uncertain - Measured inputs for the dimensionless numbers

=head1 SYNOPSIS

 use Math::RiceMath::Dimensional::Flow qw(mach);
 my $r = mach( { value => 6, std_dev => 0.3 }, 3 );
 print "$r->{value} +/- $r->{std_dev}\n";

=head1 DESCRIPTION

Internal helper of the dimensionless-number modules. A call that gets a C<{ value =E<gt> ..., std_dev =E<gt> ... }>
record in place of a number returns a hash reference with C<value>, C<std_dev>, C<gradient>, C<warning>
and C<unavailable>. Inputs are independent. Plain numeric calls never reach this module.
See L<Math::RiceMath::Dimensional/Measured inputs>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
