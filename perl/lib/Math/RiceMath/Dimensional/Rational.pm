package Math::RiceMath::Dimensional::Rational;

use 5.020;
use strict;
use warnings;
use Math::BigInt;
use Math::RiceMath::Dimensional::Error;

our $VERSION = '0.1.0';

my $I64_MIN  = Math::BigInt->new('-9223372036854775808');
my $I64_MAX  = Math::BigInt->new('9223372036854775807');
my $I128_MIN = Math::BigInt->new(-2)->bpow(127);
my $I128_MAX = Math::BigInt->new(2)->bpow(127)->bsub(1);

sub _too_large {
    return Math::RiceMath::Dimensional::Error::NoValue->throw(
        reason => 'an exact result does not fit in its integer type' );
}

sub _fits {
    my ( $v, $min, $max ) = @_;
    return $v->bcmp($min) >= 0 && $v->bcmp($max) <= 0;
}

sub _wide {
    my ($v) = @_;
    my $out = Math::BigInt->new("$v");
    return _fits( $out, $I128_MIN, $I128_MAX ) ? $out : _too_large();
}

sub _reduce {
    my ( $class, $num, $den ) = @_;
    if ( $den->is_zero ) {
        Math::RiceMath::Dimensional::Error::InvalidInput->throw(
            name   => 'divisor',
            reason => 'must not be 0'
        );
    }
    my $g = Math::BigInt::bgcd( $num->copy->babs, $den->copy->babs );
    my ( $n, $d ) = ( $num->copy->bdiv($g), $den->copy->bdiv($g) );
    if ( $d->is_neg ) {
        ( $n, $d ) = ( $n->bneg, $d->bneg );
    }
    for my $v ( $n, $d ) {
        _too_large() if !_fits( $v, $I64_MIN, $I64_MAX );
    }
    return bless { num => 0 + "$n", den => 0 + "$d" }, $class;
}

sub new {
    my ( $class, $num, $den ) = @_;
    return $class->_reduce( Math::BigInt->new("$num"), Math::BigInt->new("$den") );
}

sub from_int { return bless { num => 0 + $_[1], den => 1 }, $_[0] }
sub zero     { return $_[0]->from_int(0) }
sub one      { return $_[0]->from_int(1) }
sub numer    { return $_[0]{num} }
sub denom    { return $_[0]{den} }
sub is_zero    { return $_[0]{num} == 0 }
sub is_integer { return $_[0]{den} == 1 }

sub _parts {
    my ( $self, $other ) = @_;
    return map { Math::BigInt->new("$_") } @{$self}{qw(num den)}, @{$other}{qw(num den)};
}

sub checked_add {
    my ( $self, $other ) = @_;
    my ( $a, $b, $c, $d ) = $self->_parts($other);
    return ref($self)->_reduce( $a * $d + $c * $b, $b * $d );
}

sub checked_sub {
    my ( $self, $other ) = @_;
    my ( $a, $b, $c, $d ) = $self->_parts($other);
    return ref($self)->_reduce( $a * $d - $c * $b, $b * $d );
}

sub checked_mul {
    my ( $self, $other ) = @_;
    my ( $a, $b, $c, $d ) = $self->_parts($other);
    return ref($self)->_reduce( $a * $c, $b * $d );
}

sub checked_div {
    my ( $self, $other ) = @_;
    my ( $a, $b, $c, $d ) = $self->_parts($other);
    return ref($self)->_reduce( $a * $d, $b * $c );
}

sub checked_neg {
    my ($self) = @_;
    return ref($self)->_reduce( Math::BigInt->new("$self->{num}")->bneg,
        Math::BigInt->new("$self->{den}") );
}

sub sub_mul {
    my ( $self, $f, $p ) = @_;
    my ( $a, $b, $c, $d ) = $self->_parts($f);
    my ( $e, $g ) = map { Math::BigInt->new("$_") } @{$p}{qw(num den)};
    my $den   = _wide( $d * $g );
    my $left  = _wide( $a * $den );
    my $right = _wide( _wide( $c * $e ) * $b );
    my $num   = _wide( $left - $right );
    return ref($self)->_reduce( $num, _wide( $b * $den ) );
}

sub equals {
    my ( $self, $other ) = @_;
    return $self->{num} == $other->{num} && $self->{den} == $other->{den};
}

sub to_string {
    my ($self) = @_;
    return $self->{den} == 1 ? "$self->{num}" : "$self->{num}/$self->{den}";
}

1;

__END__

=head1 NAME

Math::RiceMath::Dimensional::Rational - Exact rationals with 64-bit parts

=head1 SYNOPSIS

    my $r = Math::RiceMath::Dimensional::Rational->new( 6, -4 );    # -3/2

=head1 DESCRIPTION

A rational is always reduced, and its denominator is greater than 0. Each
operation computes with C<Math::BigInt>, reduces, and throws a C<NoValue> error
when the result does not fit in a signed 64-bit integer. A division by 0 throws
an C<InvalidInput> error with the name C<divisor>.

=cut
