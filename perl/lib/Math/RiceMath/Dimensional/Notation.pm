package Math::RiceMath::Dimensional::Notation;
use 5.020;
use strict;
use warnings;
use utf8;
use Exporter qw(import);
use Encode   qw(encode);
use Math::BigInt;
use Math::RiceMath::Dimensional::Dimension;
use Math::RiceMath::Dimensional::Error;
our $VERSION   = 'v0.1.1';
our @EXPORT_OK = qw(format_dimension parse_dimension);
my $D       = 'Math::RiceMath::Dimensional::Dimension';
my $E       = 'Math::RiceMath::Dimensional::Error';
my @symbols = $D->BASE_SYMBOLS;
my %index   = map { $symbols[$_] => $_ } 0 .. 6;
$index{Theta} = 4;

sub format_dimension {
    my ( $d, $buf ) = @_;
    my @parts;
    for my $i ( 0 .. 6 ) {
        my $e = $d->{exponents}[$i];
        push @parts, $symbols[$i] . ( $e == 1 ? q{} : "^$e" ) if $e != 0;
    }
    my $text  = @parts ? join q{ }, @parts : '1';
    my @bytes = unpack 'C*', encode( 'UTF-8', $text );
    ( $E . '::InvalidInput' )->throw( name => 'buf', reason => 'is too short for the text' )
        if @bytes > @{$buf};
    @{$buf}[ 0 .. $#bytes ] = @bytes;
    return $text;
}

sub _invalid {
    return ( $E . '::InvalidInput' )
        ->throw( name => 'text', reason => 'must follow the dimension notation grammar' );
}

sub _exponent {
    my ($text) = @_;
    _invalid() if $text !~ m{\A[+-]?[0-9]+\z}x;
    my $n = Math::BigInt->new($text);
    _invalid() if $n < $D->I32_MIN || $n > $D->I32_MAX;
    return 0 + $n->bstr;
}

sub parse_dimension {
    my ($text) = @_;
    my @tokens = grep {length} split /[ *·]/x, $text;
    _invalid()                        if !@tokens;
    return $D->named('DIMENSIONLESS') if @tokens == 1 && $tokens[0] eq '1';
    my @out = (0) x 7;
    for my $token (@tokens) {
        my ( $symbol, $exponent ) = split /\^/x, $token, 2;
        my $e = defined $exponent ? _exponent($exponent) : 1;
        _invalid() if !exists $index{$symbol};
        my $i = $index{$symbol};
        $out[$i] += $e;
        ( $E . '::NoValue' )->throw( reason => 'an exact result does not fit in its integer type' )
            if $out[$i] < $D->I32_MIN || $out[$i] > $D->I32_MAX;
    }
    return $D->new(@out);
}
1;
__END__
=encoding utf8

=head1 NAME

Math::RiceMath::Dimensional::Notation - Dimension text in base order

C<format_dimension(d, buf)> writes UTF-8 byte integers into the caller's array
and returns text; C<InvalidInput> names C<buf> when capacity is insufficient.
C<parse_dimension(text)> accepts symbols M L T I Θ N J (or Theta), signed i32
powers and separators space, * and ·. C<1> alone is dimensionless. Invalid grammar
throws C<InvalidInput> named C<text>; overflowing repeated sums throw C<NoValue>.

=head1 SYNOPSIS

 use Math::RiceMath::Dimensional::Notation qw(parse_dimension);
 my $d = parse_dimension('M L^-1 T^-2');

=head1 DESCRIPTION

Read and write dimension text.

See L<Math::RiceMath::Dimensional> for call forms, limits, errors and examples.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 LICENSE

Copyright (c) 2026 Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
