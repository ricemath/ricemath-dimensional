package main;
use 5.020;
use strict;
use warnings;
use utf8;
use Test2::V0;
use Encode qw(decode);
use FindBin qw($Bin);
use lib "$Bin/../lib", "$Bin/lib";
use Fixture qw(read_fixture);
use Math::RiceMath::Dimensional;
use Math::RiceMath::Dimensional::Matrix qw(rank product_dimension);
use Math::RiceMath::Dimensional::Notation qw(format_dimension parse_dimension);
use Math::RiceMath::Dimensional::Nullspace qw(nullspace_basis);
my $D = Math::RiceMath::Dimensional::Dimension;
my $E = Math::RiceMath::Dimensional::Error;
my %wanted = map { $_ => 1 } qw(rank product_dimension format_dimension parse_dimension nullspace_basis);

sub invoke {
    my ($row) = @_;
    my $name = $row->{function};
    return join q{,}, @{ parse_dimension(decode(UTF-8, $row->{args}))->{exponents} }
        if $name eq parse_dimension;
    my @a = split /,/x, $row->{args};
    if ($name eq format_dimension) {
        my $d = $D->new(splice @a, 0, 7);
        my @buf = (0) x $a[0];
        return format_dimension($d, \@buf);
    }
    my $n = shift @a;
    my @vars = map { $D->new(splice @a, 0, 7) } 1 .. $n;
    return rank(\@vars) if $name eq rank;
    return join q{,}, @{ product_dimension(\@vars, \@a)->{exponents} }
        if $name eq product_dimension;
    my @out = map { [(7) x 16] } 1 .. $a[0];
    my $k = nullspace_basis(\@vars, \@out);
    return join q{,}, $k, map { @{$_}[0 .. $n-1] } @out[0 .. $k-1];
}

sub error_matches {
    my ($want, $got) = @_;
    return ref $got && $got->isa("${E}::NoValue") if $want eq NoValue;
    my ($name) = $want =~ m{\AInvalidInput:(.*)\z}x;
    return ref $got && $got->isa("${E}::InvalidInput") && $got->name eq $name;
}

subtest Given
