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
        text.matches("--example fixture_results > fixture_results.tsv")
            .count(),
        2
    );
    assert_eq!(text.matches("python/tests/test_replay.py").count(), 2);
    assert_eq!(
        text.matches("assert $LIB_PYTHON_PACKAGE.BACKEND ==")
            .count(),
        2
    );
    assert!(!text.contains("--features catalog"));
    assert!(!text.contains("catalog_results"));
    assert!(!text.contains("wheel_replay.py"));
}
