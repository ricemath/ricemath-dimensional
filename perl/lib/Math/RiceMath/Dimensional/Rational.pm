package Math::RiceMath::Dimensional::Rational;

use 5.020;
use strict;
use warnings;
use Math::BigInt;
use Math::RiceMath::Dimensional::Error;

our $VERSION = '0.1.0';

my $E    = 'Math::RiceMath::Dimensional::Error';
my @I64  = map { Math::BigInt->new($_) } '-9223372036854775808', '9223372036854775807';
my @I128 = ( Math::BigInt->new(-2)->bpow(127), Math::BigInt->new(2)->bpow(127)->bsub(1) );

sub _fits {
    my ( $v, $range ) = @_;
    return $v->bcmp( $range->[0] ) >= 0 && $v->bcmp( $range->[1] ) <= 0;
}

sub _too_large {
    return ( $E . '::NoValue' )
        ->throw( reason => 'an exact result does not fit in its integer type' );
}

sub _wide { my ($v) = @_; return _fits( $v, \@I128 ) ? $v : _too_large() }

sub _reduce {
    my ( $class, $num, $den ) = @_;
    if ( $den->is_zero ) {
        ( $E . '::InvalidInput' )->throw( name => 'divisor', reason => 'must not be 0' );
    }
    my $g = Math::BigInt::bgcd( $num->copy->babs, $den->copy->babs );
    my ( $n, $d ) = ( scalar $num->copy()->bdiv($g), scalar $den->copy()->bdiv($g) );
    ( $n, $d ) = ( $n->bneg, $d->bneg ) if $d->is_neg;
    _too_large() if grep { !_fits( $_, \@I64 ) } $n, $d;
    return bless { num => 0 + $n->bstr(), den => 0 + $d->bstr() }, $class;
}

sub _big {
    my @parts = @_;
    return map { Math::BigInt->new("$_") } @parts;
}

sub new { my ( $class, $num, $den ) = @_; return $class->_reduce( _big( $num, $den ) ) }

sub from_int   { my ( $class, $n ) = @_; return bless { num => 0 + $n, den => 1 }, $class }
sub zero       { my ($class) = @_; return $class->from_int(0) }
sub one        { my ($class) = @_; return $class->from_int(1) }
sub numer      { my ($self)  = @_; return $self->{num} }
sub denom      { my ($self)  = @_; return $self->{den} }
sub is_zero    { my ($self)  = @_; return $self->{num} == 0 }
sub is_integer { my ($self)  = @_; return $self->{den} == 1 }

# The four operands a/b and c/d, as big integers.
sub _parts {
    my ( $self, $other ) = @_;
    return _big( @{$self}{qw(num den)}, @{$other}{qw(num den)} );
}

sub checked_add {
    my ( $self, $other ) = @_;
    my ( $a, $b, $c, $d ) = _parts( $self, $other );
    return ref($self)->_reduce( $a * $d + $c * $b, $b * $d );
}

sub checked_sub {
    my ( $self, $other ) = @_;
    my ( $a, $b, $c, $d ) = _parts( $self, $other );
    return ref($self)->_reduce( $a * $d - $c * $b, $b * $d );
}

sub checked_mul {
    my ( $self, $other ) = @_;
    my ( $a, $b, $c, $d ) = _parts( $self, $other );
    return ref($self)->_reduce( $a * $c, $b * $d );
}

sub checked_div {
    my ( $self, $other ) = @_;
    my ( $a, $b, $c, $d ) = _parts( $self, $other );
    return ref($self)->_reduce( $a * $d, $b * $c );
}

sub checked_neg {
    my ($self) = @_;
    my ( $n, $d ) = _big( @{$self}{qw(num den)} );
    return ref($self)->_reduce( $n->bneg, $d );
}

sub sub_mul {
    my ( $self, $f, $p )  = @_;
    my ( $a, $b, $c, $d ) = _parts( $self, $f );
    my ( $e, $g )         = _big( @{$p}{qw(num den)} );
    my $den = _wide( $d * $g );
    my $num = _wide( _wide( $a * $den ) - _wide( _wide( $c * $e ) * $b ) );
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

=head1 DESCRIPTION

A rational is always reduced, with a denominator above 0. Each operation uses
C<Math::BigInt> and throws C<NoValue> when the result leaves the signed 64-bit
range. A division by 0 throws C<InvalidInput> with the name C<divisor>.

=cut
