//! Given the pinned CI template, local workflows keep its platforms and wheel replay.

#[test]
fn workflows_are_local_and_use_portable_runners() {
    // Given all workflows, when their source is checked, then actions are local to each job.
    for entry in std::fs::read_dir(".github/workflows").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "yml") {
            let text = std::fs::read_to_string(&path).unwrap();
            for line in text.lines() {
                assert!(
                    !(line.contains("uses:") && line.contains("/.github/workflows/")),
                    "{}: {line}",
                    path.display()
                );
            }
            for forbidden in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
                assert!(!text.contains(forbidden), "{}: {forbidden}", path.display());
            }
        }
    }
}

#[test]
fn wheels_replay_dimensional_fixtures_on_every_platform() {
    // Given built wheels, when each platform tests them, then the installed package replays fixtures.
    let text = include_str!("../.github/workflows/wheels.yml");
    assert!(text.contains("manylinux2014_i686"));
    assert!(text.contains("musllinux_1_2_aarch64"));
    assert!(text.contains("windows-11-arm"));
    assert_eq!(
        text.matches("--example \"$LIB_REPLAY_EXAMPLE\" > fixture_results.tsv")
            .count(),
        4
    );
    assert_eq!(text.matches("python/tests/test_replay.py").count(), 3);
    assert_eq!(
        text.matches("assert $LIB_PYTHON_PACKAGE.BACKEND ==")
            .count(),
        2
    );
    assert!(!text.contains("--features catalog"));
    assert!(!text.contains("catalog_results"));
    assert!(!text.contains("wheel_replay.py"));
}

#[test]
fn platform_and_archive_workflows_match_the_pinned_template() {
    // Given the source copies, when library names change, then both workflows retain all template jobs.
    for (source, workflow) in [
        (
            include_str!("../docs/sources/ci-template/release-ci.yml"),
            include_str!("../.github/workflows/release-ci.yml"),
        ),
        (
            include_str!("../docs/sources/ci-template/c-release.yml"),
            include_str!("../.github/workflows/c-release.yml"),
        ),
    ] {
        // The archive workflow also ships the optional header; the shared template copy stays as it is.
        let expected = source
            .replace(
                "          cp capi/include/\"$LIB_HEADER\" \"$package/include/\"\n",
                "          cp capi/include/\"$LIB_HEADER\" \"$package/include/\"\n          cp capi/include/ricemath_dimensional_uncertain.h \"$package/include/\"\n",
            )
            .replace(
                "            grep -q \"include/$LIB_HEADER\" listing.txt\n",
                "            grep -q \"include/$LIB_HEADER\" listing.txt\n            grep -q \"include/ricemath_dimensional_uncertain.h\" listing.txt\n",
            )
            .replace("ricemath-roots", "ricemath-dimensional")
            .replace("ricemath_roots", "ricemath_dimensional")
            .replace("pyrmathroots", "pyrmathdimensional")
            .replace(
                "LIB_REPLAY_EXAMPLE: catalog_results",
                "LIB_REPLAY_EXAMPLE: fixture_results",
            );
        // The archive workflow also writes a pkg-config file, a parts list and a build proof.
        let expected = expected
            .replace(
                "      - name: Compile and link the staged Unix libraries\n",
                "      - name: Write the pkg-config file\n        if: runner.os != 'Windows'\n        run: python3 -I tools/c_pkg_config.py \"$PACKAGE\" \"$LIB_CAPI_FILE\"\n      - name: Compile and link the staged Unix libraries\n",
            )
            .replace(
                "    permissions:\n      contents: write\n    steps:\n",
                "    permissions:\n      contents: write\n      id-token: write\n      attestations: write\n    steps:\n",
            )
            .replace(
                "      - name: Attach the verified archives to the tag release\n",
                "      - name: Parts list\n        run: python3 -I tools/make_sbom.py ricemath-dimensional-capi dist/ricemath-dimensional-capi.cdx.json\n      - name: Build proof\n        if: ${{ !github.event.repository.private }}\n        uses: actions/attest@1e69f48acb82d1966a394da916b4c1698aa569d6 # v4.2.2\n        with:\n          subject-path: \"dist/*.*\"\n      - name: Proof of the parts list\n        if: ${{ !github.event.repository.private }}\n        uses: actions/attest@1e69f48acb82d1966a394da916b4c1698aa569d6 # v4.2.2\n        with:\n          subject-path: \"dist/*.*\"\n          sbom-path: dist/ricemath-dimensional-capi.cdx.json\n      - name: Attach the verified archives to the tag release\n",
            )
            .replace(" --clobber", " dist/ricemath-dimensional-capi.cdx.json --clobber");
        // The release workflow runs the whole C package test set in every platform job (native,
        // musl, emulated), so every capi/tests/*.rs file runs there. The shared template copy stays as it is.
        let expected = if workflow.contains("Test the C library Rust package tests") {
            expected
                .replace(
                    "        run: cargo build --release --locked -p \"$LIB_CAPI_PACKAGE\"\n      - name: C smoke test on Linux and macOS\n",
                    "        run: cargo build --release --locked -p \"$LIB_CAPI_PACKAGE\"\n      - name: Test the C library Rust package tests\n        run: cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"\n      - name: C smoke test on Linux and macOS\n",
                )
                .replace(
                    "              cargo build --release --locked -p \"$LIB_CAPI_PACKAGE\"\n            '\n",
                    "              cargo build --release --locked -p \"$LIB_CAPI_PACKAGE\"\n              cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"\n            '\n",
                )
                .replace(
                    "          (cd \"$RUNNER_TEMP\"/unpacked/${LIB_CRATE}-* && cross test --release --target ${{ matrix.target }})\n",
                    "          (cd \"$RUNNER_TEMP\"/unpacked/${LIB_CRATE}-* && cross test --release --target ${{ matrix.target }})\n      - name: Test the C library Rust package tests\n        env:\n          CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml\n        run: cross test --release --locked -p \"$LIB_CAPI_PACKAGE\" --target ${{ matrix.target }}\n",
                )
        } else {
            expected
        };
        assert_eq!(workflow, expected);
    }
    let source = include_str!("../docs/sources/ci-template/wheels.yml");
    let workflow = include_str!("../.github/workflows/wheels.yml");
    let matrix = |text: &str| {
        text.split_once("      matrix:\n")
            .unwrap()
            .1
            .split_once("    steps:\n")
            .unwrap()
            .0
            .to_owned()
    };
    assert_eq!(matrix(workflow), matrix(source));
    for value in [
        "LIB_CAPI_PACKAGE: ricemath-dimensional-capi",
        "LIB_CAPI_FILE: ricemath_dimensional_capi",
        "LIB_WASM_PACKAGE: ricemath-dimensional-wasm",
        "LIB_PYTHON_PACKAGE: pyrmathdimensional",
        "LIB_RESULTS_VARIABLE: RICEMATH_DIMENSIONAL_RESULTS",
    ] {
        assert!(workflow.contains(value));
    }
}
