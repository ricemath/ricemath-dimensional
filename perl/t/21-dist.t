package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Archive::Tar;
use Carp               qw(croak);
use Cwd                qw(getcwd);
use ExtUtils::Manifest qw(manicheck filecheck);
use File::Copy         qw(copy);
use File::Find         qw(find);
use File::Path         qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($Bin);

sub inventory {
    my @files;
    find(
        {   no_chdir => 1,
            wanted   => sub {
                push @files, $File::Find::name if -f $File::Find::name;
            }
        },
        "$Bin/.."
    );
    return [ sort @files ];
}

sub run_command {
    my (@command) = @_;
    open my $run, '-|', @command or croak "Cannot run @command: $!";
    my @output  = <$run>;
    my $success = close $run;
    ok( $success, "@command succeeds" ) or diag join q{}, @output;
    return;
}

subtest 'Given the dist, when built outside the tree, then distcheck and the tarball succeed' =>
    sub {
    my ($make) = grep { -f $_ && -x _ }
        map { File::Spec->catfile( $_, 'make' ) } File::Spec->path;
    skip_all 'make is missing; distribution checks require make' if !$make;
    my $before        = inventory();
    my $origin        = getcwd();
    my $temp          = tempdir( 'dimensional-dist-XXXXXX', TMPDIR => 1, CLEANUP => 1 );
    my $relative_temp = File::Spec->abs2rel( $temp, "$Bin/../.." );
    croak 'Temporary distribution must be outside the checkout'
        if $relative_temp !~ m{\A[.][.](?:/|\\|\z)}x;
    find(
        {   no_chdir => 1,
            wanted   => sub {
                return if !-f $File::Find::name;
                my $relative = File::Spec->abs2rel( $File::Find::name, "$Bin/.." );
                my ( $volume, $directories ) = File::Spec->splitpath($relative);
                make_path( File::Spec->catdir( $temp, $directories ) );
                copy( $File::Find::name, File::Spec->catfile( $temp, $relative ) )
                    or croak "Cannot copy $relative: $!";
            }
        },
        "$Bin/.."
    );
    chdir $temp or croak "Cannot enter temporary distribution: $!";
    is( [ manicheck() ], [], 'all manifest entries exist' );
    is( [ filecheck() ], [], 'all distribution files are in MANIFEST' );
    run_command( $^X,   'Makefile.PL' );
    run_command( $make, '-j', '2', 'distcheck' );
    run_command( $make, '-j', '2', 'dist' );
    my @archives = glob '*.tar.gz';
    is( scalar @archives, 1, 'one distribution tarball' );

    if (@archives) {
        my $tar = Archive::Tar->new( $archives[0], 1 );
        ok( $tar, 'tarball can be read' );
        my @files = $tar->list_files;
        for my $required (qw(examples/example.pl t/20-docs.t t/21-dist.t)) {
            ok( scalar( grep {m{/\Q$required\E\z}x} @files ), "$required is packaged" );
        }
    }
    chdir $origin or croak "Cannot restore working directory: $!";
    is( inventory(), $before, 'distribution commands left no file in the source tree' );
    };
done_testing;
1;
