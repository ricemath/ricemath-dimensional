package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Carp    qw(croak);
use FindBin qw($Bin);
use lib "$Bin/../lib";
use Math::RiceMath::Dimensional;
use Math::RiceMath::Dimensional::Flow;
use Math::RiceMath::Dimensional::Forces;
use Math::RiceMath::Dimensional::Heat;
use Math::RiceMath::Dimensional::Mass;
use Math::RiceMath::Dimensional::Convection;
use Math::RiceMath::Dimensional::Uncertain;

my $E      = 'Math::RiceMath::Dimensional::Error';
my $U      = 'Math::RiceMath::Dimensional::Uncertain';
my $path   = "$Bin/../../tests/data/uncertain_reference.tsv";
my %module = (
    flow       => 'Flow',
    forces     => 'Forces',
    heat       => 'Heat',
    mass       => 'Mass',
    convection => 'Convection'
);

# Run a code block and return its warnings, then its result.
sub warned {
    my ($code) = @_;
    my @warning;
    local $SIG{__WARN__} = sub { push @warning, @_ };
    my $result = $code->();
    return \@warning, $result;
}

sub rows {
    open my $in, '<', $path or croak "Cannot open $path: $!";
    my @line = <$in>;
    close $in or croak "Cannot close $path: $!";
    my @rows;
    for my $line (@line) {
        chomp $line;
        next if $line =~ m{\A\#}x;
        my @f = split /\t/x, $line, -1;
        next if @f < 7 || $f[3] != 0;
        push @rows,
            {
            name => $f[0],
            x    => [ split /,/x, $f[1] ],
            u    => [ split /,/x, $f[2] ],
            g    => [ split /,/x, $f[4] ],
            s    => $f[5],
            rtol => $f[6]
            };
    }
    return @rows;
}

sub code {
    my ($full) = @_;
    my ( $m, $f ) = split /::/x, $full;
    return "Math::RiceMath::Dimensional::$module{$m}"->can($f);
}

sub close_to {
    my ( $got, $want, $rtol ) = @_;
    return abs( $got - $want ) <= $rtol * abs($want) + 1e-300;
}

subtest 'Given plain numeric calls, when run, then results are unchanged' => sub {
    is( Math::RiceMath::Dimensional::Flow::mach( 6, 3 ), 2, 'mach' );
    my $e = dies { Math::RiceMath::Dimensional::Flow::mach( -1, 3 ) };
    isa_ok( $e, ["${E}::InvalidInput"], 'core error' );
    is( $e->name, 'v', 'name kept' );
    ok( !ref Math::RiceMath::Dimensional::Heat::prandtl( 1, 2, 3 ), 'plain result is a number' );
};

SKIP: {
    skip 'tests/data/uncertain_reference.tsv is not in this tree', 2 if !-e $path;
    my @row = rows();
    subtest 'Given the reference rows, when measured inputs run, then they match' => sub {
        ok( scalar @row, 'rows found' );
        for my $r (@row) {
            my $f     = code( $r->{name} ) or croak "no function $r->{name}";
            my @x     = @{ $r->{x} };
            my $plain = $f->(@x);
            my @all   = map { { value => $x[$_], std_dev => $r->{u}[$_] } } 0 .. $#x;
            my ( $w, $got ) = warned( sub { $f->(@all) } );
            my $label = $r->{name};
            ok( close_to( $got->{std_dev}, $r->{s}, $r->{rtol} ), "$label std_dev" )
                or diag "$got->{std_dev} vs $r->{s}";
            is( $got->{value}, $plain, "$label nominal bits" );

            for my $i ( 0 .. $#x ) {
                ok( close_to( $got->{gradient}[$i], $r->{g}[$i], $r->{rtol} ),
                    "$label gradient $i" );
                my @one = @x;
                $one[$i] = { value => $x[$i], std_dev => $r->{u}[$i] };
                my ( $w1, $mixed ) = warned( sub { $f->(@one) } );
                my $want = abs( $r->{g}[$i] ) * $r->{u}[$i];
                ok( close_to( $mixed->{std_dev}, $want, $r->{rtol} ), "$label mixed position $i" );
            }
            my @exact = map { { value => $_, std_dev => 0 } } @x;
            my ( $w2, $zero ) = warned( sub { $f->(@exact) } );
            is( $zero->{std_dev}, 0, "$label exact inputs" );
        }
    };
    subtest 'Given independent inputs with a temperature difference, then variance adds' => sub {
        my $r = Math::RiceMath::Dimensional::Heat::jakob(
            4,
            { value => 10, std_dev => 0.5 },
            { value => 2,  std_dev => 0.1 }
        );
        my @g   = @{ $r->{gradient} };
        my $var = ( $g[1] * 0.5 )**2 + ( $g[2] * 0.1 )**2;
        ok( close_to( $r->{std_dev}**2, $var, 1e-12 ), 'sum of squares in order' );
        ok( defined $g[0],                             'gradient includes exact inputs' );
    };
}

subtest 'Given invalid inputs, when run, then the error names the cause' => sub {
    my $inf = 9**9**9;
    for my $bad ( -1, $inf, $inf - $inf ) {
        my $e
            = dies { Math::RiceMath::Dimensional::Flow::mach( { value => 1, std_dev => $bad }, 2 ) };
        isa_ok( $e, ["${E}::BadStdDev"], 'bad std_dev' );
        like( "$e", qr{std_dev}x, 'message names std_dev' );
    }
    my $o = dies { Math::RiceMath::Dimensional::Flow::mach( bless( {}, 'Uncertain' ), 2 ) };
    like( "$o", qr{correlations}x, 'object refused' );
    my $c = dies { Math::RiceMath::Dimensional::Flow::mach( { value => -1, std_dev => 0 }, 2 ) };
    isa_ok( $c, ["${E}::InvalidInput"], 'core reason' );
    is( $c->reason, 'must be finite and not negative', 'reason kept' );
};

subtest 'Given a two-deviation interval past a range, when run, then carp says near_limit' => sub {
    my ( $w, $r )
        = warned(
        sub { Math::RiceMath::Dimensional::Flow::mach( { value => 0.1, std_dev => 0.1 }, 2 ) } );
    is( scalar @{$w}, 1, 'one warning' );
    like( $w->[0], qr{near_limit:[ ]v}x, 'names the input' );
    is( $r->{warning}, 'near_limit: v', 'in the result' );
    ok( defined $r->{std_dev}, 'full result' );
};

subtest 'Given seam steps, when scaled, then corners are finite and jumps are marked' => sub {
    is( $U->can('seam_class')->( 1, 0 ),      'smooth', 'zero step' );
    is( $U->can('seam_class')->( 1, 0.01 ),   'corner', 'at threshold' );
    is( $U->can('seam_class')->( 1, 0.011 ),  'jump',   'above threshold' );
    is( $U->can('corner_scale')->( 2, 0.02 ), 1.01,     'scale (u+s)/u' );
    is( $U->can('corner_scale')->( 0, 0 ),    1,        'finite for u=s=0' );
};

subtest 'Given a vertical tangent, when run, then only affected outputs are undef' => sub {
    my $thiele = Math::RiceMath::Dimensional::Mass->can('thiele_modulus');
    my ( $w, $r ) = warned( sub { $thiele->( 1, { value => 0, std_dev => 0.1 }, 1 ) } );
    is( $r->{value},       0,     'value stays' );
    is( $r->{gradient}[1], undef, 'affected slope is undef' );
    is( $r->{gradient}[0], 0,     'unaffected slope is normal' );
    is( $r->{std_dev},     undef, 'std_dev is undef' );
    ok( exists $r->{unavailable}{std_dev}, 'reason given' );
    my ( $w2, $q ) = warned( sub { $thiele->( 1, { value => 0, std_dev => 0 }, 1 ) } );
    is( $q->{std_dev}, 0, 'exact input stays normal' );
};

done_testing;
1;
