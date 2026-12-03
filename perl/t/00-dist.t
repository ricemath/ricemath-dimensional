use 5.020;
use strict;
use warnings;

use Test2::V0;
use File::Find qw(find);
use FindBin qw($Bin);

use lib "$Bin/../lib";
use Math::RiceMath::Dimensional ();

subtest 'Given the dist, when loaded, then the module is available' => sub {
    ok( Math::RiceMath::Dimensional->VERSION, 'module loads with a version' );
};

subtest 'Given the dist, when inventoried, then MANIFEST lists exactly its files' => sub {
    open my $manifest, '<', "$Bin/../MANIFEST" or die "Cannot open MANIFEST: $!";
    my @listed = <$manifest>;
    close $manifest or die "Cannot close MANIFEST: $!";
    chomp @listed;
    my @actual;
    find(
        {
            no_chdir => 1,
            wanted   => sub {
                return if !-f $File::Find::name;
                my $name = $File::Find::name;
                $name =~ s{\A\Q$Bin/../\E}{};
                push @actual, $name;
            },
        },
        "$Bin/.."
    );
    is( [ sort @listed ], [ sort @actual ], 'manifest and files agree, including dotfiles' );
};

subtest 'Given Cargo.toml, when compared, then the Perl version agrees' => sub {
    open my $cargo, '<', "$Bin/../../Cargo.toml" or die "Cannot open Cargo.toml: $!";
    my $version;
    while ( my $line = <$cargo> ) {
        if ( $line =~ /\Aversion\s*=\s*"([^"]+)"/msx ) {
            $version = $1;
            last;
        }
    }
    close $cargo or die "Cannot close Cargo.toml: $!";
    ok( defined $version, 'Cargo version found' );
    is( $Math::RiceMath::Dimensional::VERSION, $version, 'versions agree' );
};

done_testing;
