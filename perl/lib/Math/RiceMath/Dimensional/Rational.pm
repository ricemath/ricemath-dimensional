package Math::RiceMath::Dimensional::Rational;

use 5.020;
use strict;
use warnings;
use Math::BigInt;
use Math::RiceMath::Dimensional::Error;

our $VERSION = '0.1.0';

my $E = 'Math::RiceMath::Dimensional::Error';
my @I64  = map { Math::BigInt->new($_) } '-9223372036854775808', '9223372036854775807';
my @I128 = ( Math::BigInt->new(-2)->bpow(127), Math::BigInt->new(2)->bpow(127)->bsub(1) );

sub _fits { return $_[0]->bcmp( $_[1][0] ) >= 0 && $_[0]->bcmp( $_[1][1] ) <= 0 }

sub _too_large { return ( $E . '::NoValue' )->throw( reason => 'an exact result does not fit in its integer type' ) }

sub _wide { return _fits( $_[0], \@I128 ) ? $_[0] : _too_large() }

sub _reduce {
    my ( $class, $num, $den ) = @_;
    if ( $den->is_zero ) {
        ( $E . '::InvalidInput' )->throw( name => 'divisor', reason => 'must not be 0' );
    }
    my $g = Math::BigInt::bgcd( $num->copy->babs, $den->copy->babs );
    my ( $n, $d ) = ( scalar $num->copy->bdiv($g), scalar $den->copy->bdiv($g) );
    ( $n, $d ) = ( $n->bneg, $d->bneg ) if $d->is_neg;
    _too_large() if grep { !_fits( $_, \@I64 ) } $n, $d;
    return bless { num => 0 + "$n", den => 0 + "$d" }, $class;
}

sub _big { return map { Math::BigInt->new("$_") } @_ }

sub new { return $_[0]->_reduce( _big( $_[1], $_[2] ) ) }

sub from_int { return bless { num => 0 + $_[1], den => 1 }, $_[0] }
sub zero     { return $_[0]->from_int(0) }
sub one      { return $_[0]->from_int(1) }
sub numer    { return $_[0]{num} }
sub denom    { return $_[0]{den} }
sub is_zero    { return $_[0]{num} == 0 }
sub is_integer { return $_[0]{den} == 1 }

# The four operands a/b and c/d, as big integers.
sub _parts { return _big( @{ $_[0] }{qw(num den)}, @{ $_[1] }{qw(num den)} ) }

sub checked_add { my ( $a, $b, $c, $d ) = _parts(@_); return ref( $_[0] )->_reduce( $a * $d + $c * $b, $b * $d ) }
sub checked_sub { my ( $a, $b, $c, $d ) = _parts(@_); return ref( $_[0] )->_reduce( $a * $d - $c * $b, $b * $d ) }
sub checked_mul { my ( $a, $b, $c, $d ) = _parts(@_); return ref( $_[0] )->_reduce( $a * $c, $b * $d ) }
sub checked_div { my ( $a, $b, $c, $d ) = _parts(@_); return ref( $_[0] )->_reduce( $a * $d, $b * $c ) }

sub checked_neg {
    my ( $n, $d ) = _big( @{ $_[0] }{qw(num den)} );
    return ref( $_[0] )->_reduce( $n->bneg, $d );
}

sub sub_mul {
    my ( $self, $f, $p ) = @_;
    my ( $a, $b, $c, $d ) = _parts( $self, $f );
    my ( $e, $g ) = _big( @{$p}{qw(num den)} );
    my $den = _wide( $d * $g );
    my $num = _wide( _wide( $a * $den ) - _wide( _wide( $c * $e ) * $b ) );
    return ref($self)->_reduce( $num, _wide( $b * $den ) );
}

sub equals { return $_[0]{num} == $_[1]{num} && $_[0]{den} == $_[1]{den} }

sub to_string { return $_[0]{den} == 1 ? "$_[0]{num}" : "$_[0]{num}/$_[0]{den}" }

1;

__END__

=head1 NAME

Math::RiceMath::Dimensional::Rational - Exact rationals with 64-bit parts

=head1 DESCRIPTION

A rational is always reduced, with a denominator above 0. Each operation uses
C<Math::BigInt> and throws C<NoValue> when the result leaves the signed 64-bit
range. A division by 0 throws C<InvalidInput> with the name C<divisor>.

=cut
