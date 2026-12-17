#!/bin/sh
# Build the C library, install a copy of the package under target/r and run the tests.
# Run from the repository root: sh r/tools/run_tests.sh
set -eu
root=$(pwd)
cargo build --offline --locked -j 2 --release -p ricemath-dimensional-capi
mkdir -p target/r/lib target/r/pkg
cp -R r/. target/r/pkg/
export RICEMATH_DIMENSIONAL_INCLUDE="$root/capi/include"
export RICEMATH_DIMENSIONAL_LIB="$root/target/release/libricemath_dimensional_capi.a"
R CMD INSTALL --preclean -l target/r/lib target/r/pkg
# Expected results of the functions that no fixture covers, computed by the C library.
cc -std=c99 -Wall -Wextra -Werror -I capi/include r/tools/c_results.c "$RICEMATH_DIMENSIONAL_LIB" \
    -lpthread -ldl -lm -o target/r/c_results
target/r/c_results > target/r/c_results.tsv
RICEMATH_REPO="$root" R_LIBS="$root/target/r/lib" Rscript -e \
    'testthat::test_dir("r/tests/testthat", package = "ricemathdimensional", load_package = "installed", stop_on_failure = TRUE, stop_on_warning = TRUE)'
