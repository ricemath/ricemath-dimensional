package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use Carp          qw(croak);
use File::Find    qw(find);
use File::Compare qw(compare);
use File::Spec;
use FindBin qw($Bin);
use version ();

use lib "$Bin/../lib";
use Math::RiceMath::Dimensional ();

subtest 'Given the dist, when loaded, then the module is available' => sub {
    ok( Math::RiceMath::Dimensional->VERSION,                      'module loads with a version' );
    ok( version::is_strict($Math::RiceMath::Dimensional::VERSION), 'version is strict' );
    is( $Math::RiceMath::Dimensional::VERSION, 'v0.1.1', 'release version' );
};

subtest 'Given the dist, when inventoried, then MANIFEST lists exactly its files' => sub {
    open my $manifest, '<', "$Bin/../MANIFEST" or croak "Cannot open MANIFEST: $!";
    my @listed = <$manifest>;
    close $manifest or croak "Cannot close MANIFEST: $!";
    chomp @listed;
    @listed = grep { !m{\A(?:META[.](?:yml|json)|MYMETA[.](?:yml|json))\z}x } @listed;
    my @actual;
    find(
        {   no_chdir => 1,
            wanted   => sub {
                return if !-f $File::Find::name;
                my $name = $File::Find::name;
                $name =~ s{\A\Q$Bin/../\E}{}x;
                return
                    if $name
                    =~ m{\A(?:META[.](?:yml|json)|MYMETA[.](?:yml|json)|Makefile|pm_to_blib)\z}x;
                return if $name =~ m{\Ablib/}x;
                push @actual, $name;
            },
        },
        "$Bin/.."
    );
    is( [ sort @listed ], [ sort @actual ], 'manifest and files agree, including dotfiles' );
};

subtest 'Given Cargo.toml, when compared, then the Perl version agrees' => sub {
    skip_all 'repository checkout required' if !-f "$Bin/../../Cargo.toml";
    open my $cargo, '<', "$Bin/../../Cargo.toml" or croak "Cannot open Cargo.toml: $!";
    my $version;
    while ( my $line = <$cargo> ) {
        if ( $line =~ /\Aversion\s*=\s*"([^"]+)"/msx ) {
            $version = $1;
            last;
        }
    }
    close $cargo or croak "Cannot close Cargo.toml: $!";
    ok( defined $version, 'Cargo version found' );
    is( version->parse($Math::RiceMath::Dimensional::VERSION),
        version->parse("v$version"),
        'versions agree'
    );
};

subtest 'Given bundled fixtures, when in the checkout, then their bytes match the sources' => sub {
    skip_all 'repository checkout required' if !-d "$Bin/../../tests/fixtures";
    for my $path ( glob File::Spec->catfile( $Bin, 'fixtures', '*.tsv' ) ) {
        my ( $volume, $directories, $file ) = File::Spec->splitpath($path);
        my $source = File::Spec->catfile( $Bin, '..', '..', 'tests', 'fixtures', $file );
        $source = File::Spec->catfile( $Bin, '..', '..', 'tests', 'data', $file ) if !-f $source;
        is( compare( $path, $source ), 0, "$file matches its generated source" );
    }
};

done_testing;

1;
