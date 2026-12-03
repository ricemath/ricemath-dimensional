package Math::RiceMath::Dimensional::Flow;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::Dimensional::Error;
use POSIX qw(frexp ldexp isfinite);
our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(reynolds reynolds_kinematic mach froude euler);

# Internal shared evaluator; factor indices preserve the Rust operation order.
sub evaluate {
    my ( $rules, $names, $values, $factors ) = @_;
    my ( $num, $den, $root ) = @{$factors};
    my @names  = split q{ }, $names;
    my @reason = (
        'must be finite and greater than 0',
        'must be finite and not negative',
        'must be finite'
    );
    for my $i ( 0 .. $#names ) {
        my $x    = $values->[$i];
        my $rule = substr $rules, $i, 1;
        my $kind = $rule eq 'P' ? 0 : $rule eq 'N' ? 1 : 2;
        Math::RiceMath::Dimensional::Error::InvalidInput->throw(
            name   => $names[$i],
            reason => $reason[$kind]
        ) if !isfinite($x) || ( $kind == 0 ? $x <= 0 : $kind == 1 && $x < 0 );
    }
    my ( $m, $e ) = ( 1, 0 );
    for my $i ( @{$num} ) {
        my ( $fx, $ex ) = frexp( $values->[$i] );
        my ( $mm, $em ) = frexp( $m * $fx );
        ( $m, $e ) = ( $mm, $e + $ex + $em );
    }
    for my $i ( @{$den} ) {
        my ( $fx, $ex ) = frexp( $values->[$i] );
        my ( $mm, $em ) = frexp( $m / $fx );
        ( $m, $e ) = ( $mm, $e + $em - $ex );
    }
    if ($root) {
        if ( $e % 2 != 0 ) { $m *= 2; $e -= 1; }
        $m = sqrt($m);
        $e /= 2;
    }
    my $value = ldexp( $m, $e );
    Math::RiceMath::Dimensional::Error::NoValue->throw( reason => 'the result is not finite' )
        if !isfinite($value);
    return $value;
}

sub reynolds {
    my @value = @_;
    return evaluate( 'PNPP', 'rho v l mu', \@value, [ [ 0, 1, 2 ], [3], 0 ] );
}

sub reynolds_kinematic {
    my @value = @_;
    return evaluate( 'NPP', 'v l nu', \@value, [ [ 0, 1 ], [2], 0 ] );
}

sub mach {
    my @value = @_;
    return evaluate( 'NP', 'v c', \@value, [ [0], [1], 0 ] );
}

sub froude {
    my @value = @_;
    return evaluate( 'NPP', 'v g l', \@value, [ [ 0, 0 ], [ 1, 2 ], 1 ] );
}

sub euler {
    my @value = @_;
    return evaluate( 'FPP', 'dp rho v', \@value, [ [0], [ 1, 2, 2 ], 0 ] );
}

1;

__END__

=head1 NAME

Math::RiceMath::Dimensional::Flow - Dimensionless flow numbers

=head1 DESCRIPTION

Uses coherent units and Rust factor order. P means finite and positive; N means
finite and nonnegative; F means finite with either sign. Checks all arguments
in signature order before computing. Throws C<Error::InvalidInput> for the first
invalid argument and C<Error::NoValue> if the result is not finite.

=head2 reynolds( $rho, $v, $l, $mu )

C<(rho v l) / (mu)>. Input rules in order: C<PNPP>.

=head2 reynolds_kinematic( $v, $l, $nu )

C<(v l) / (nu)>. Input rules in order: C<NPP>.

=head2 mach( $v, $c )

C<(v) / (c)>. Input rules in order: C<NP>.

=head2 froude( $v, $g, $l )

C<sqrt((v v) / (g l))>. Input rules in order: C<NPP>.

=head2 euler( $dp, $rho, $v )

C<(dp) / (rho v v)>. Input rules in order: C<FPP>.

=cut
