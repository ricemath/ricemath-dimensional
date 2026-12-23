#!/usr/bin/env bash
# Install the tools and Rust targets that tools/gate.sh requires.
# Downloads stay here so the gate can run offline.
set -euo pipefail
cd "$(dirname "$0")/../.."

sudo apt-get update
sudo apt-get install -y binutils build-essential clang-tidy cppcheck \
  gcc-mingw-w64-x86-64 octave-dev libperl-critic-perl libtest2-suite-perl \
  octave cpanminus wine wine64 r-base r-cran-testthat openjdk-22-jdk dotnet-sdk-10.0

# One fixed Perl::Tidy, in the folder that tools/gate.sh puts on its path.
# The ci.yml gate step names the same version.
PERL_TIDY_VERSION="${PERL_TIDY_VERSION:-20250105}"
cpanm --notest --local-lib "$HOME/perl5" \
  "SHANCOCK/Perl-Tidy-${PERL_TIDY_VERSION}.tar.gz"

rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu

sudo npm install --global typescript@5.9.3

python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44

go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0

cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
