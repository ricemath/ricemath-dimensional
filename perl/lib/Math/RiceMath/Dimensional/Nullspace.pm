package Math::RiceMath::Dimensional::Nullspace;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::BigInt;
use Math::RiceMath::Dimensional::Matrix;
use Math::RiceMath::Dimensional::Rational;
our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(nullspace_basis);
my $R = 'Math::RiceMath::Dimensional::Rational';

sub _i64 {
    my ($n) = @_;
    return $R->new( $n->bstr, 1 )->numer;
}

sub _primitive {
    my ( $e, $free ) = @_;
    my @v = map { $R->zero } 1 .. 16;
    $v[$free] = $R->one;
    my $p = $e->pivots;
    for my $i ( 0 .. $#{$p} ) { $v[ $p->[$i] ] = $e->entry( $i, $free )->checked_neg }
    my $multiple = Math::BigInt->new(1);
    for my $v (@v) {
        $multiple = $multiple->blcm( $v->denom );
        _i64($multiple);
    }
    my @ints = map { scalar $multiple->copy->bdiv( $_->denom )->bmul( $_->numer ) } @v;
    my $g    = Math::BigInt->new(0);
    for my $n (@ints) { _i64($n); $g = $g->bgcd( $n->copy->babs ) }
    return [ map { _i64( scalar $_->bdiv($g) ) } @ints ];
}

sub nullspace_basis {
    my ( $vars, $out ) = @_;
    my $e     = Math::RiceMath::Dimensional::Matrix::Echelon->new($vars);
    my $count = $e->variables - $e->rank;
    Math::RiceMath::Dimensional::Error::InvalidInput->throw(
        name   => 'out',
        reason => 'must hold vars.len() - rank vectors'
    ) if @{$out} < $count;
    my %pivot   = map { $_ => 1 } @{ $e->pivots };
    my $written = 0;
    for my $j ( 0 .. $e->variables - 1 ) {
        next if $pivot{$j};
        $out->[ $written++ ] = _primitive( $e, $j );
    }
    return $count;
}
1;
__END__
=head1 NAME

Math::RiceMath::Dimensional::Nullspace - Primitive integer dimensionless groups

=head1 FUNCTIONS

C<nullspace_basis(vars, out)> writes one 16-entry vector per free column in
increasing order and returns their count. Each free entry is positive, with zero
padding after the variables. Remaining output rows stay unchanged. Variable
rules match Matrix; insufficient output rows throw C<InvalidInput> named C<out>.
Exact arithmetic throws C<NoValue> on an i64 overflow.

=cut
