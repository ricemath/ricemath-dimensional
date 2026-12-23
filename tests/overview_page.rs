//! Overview page checks: worked example, anchors, drawings.

use ricemath_dimensional::reynolds;

fn page() -> String {
    std::fs::read_to_string("docs/pages/functions.md").unwrap()
}

#[test]
fn worked_example_agrees_with_the_library() {
    // Given the worked example, when reynolds runs on its inputs, then it gives 100000.
    let value = reynolds(1000.0_f64, 2.0, 0.05, 0.001).unwrap();
    assert!((value - 100_000.0).abs() <= 1e-9 * 100_000.0);
    assert!(page().contains("= 100000, with unit 1"));
}

#[test]
fn overview_labels_and_anchors_are_present() {
    // Given the page, when the overview is read, then labels exist and task anchors resolve.
    let page = page();
    let intro = page
        .split("## In plain words\n")
        .nth(1)
        .unwrap()
        .split("## Words to know")
        .next()
        .unwrap();
    for label in [
        "**What you can do with it:**",
        "**Who uses it:**",
        "**Main topics:**",
    ] {
        assert!(intro.contains(label), "missing {label}");
    }
    let tasks = intro.split("**Who uses it:**").next().unwrap();
    let mut count = 0;
    for part in tasks.split("](#").skip(1) {
        let name = part.split(')').next().unwrap();
        assert!(page.contains(&format!("### {name}\n")), "no section {name}");
        count += 1;
    }
    assert!(count >= 3);
    let fit = page.find("## How the parts fit together").unwrap();
    assert!(page.find("## Words to know").unwrap() < fit);
}

#[test]
fn drawings_are_small_and_safe() {
    // Given the drawings, when read, then each is small, titled and free of scripts.
    let page = page();
    let mut found = 0;
    for entry in std::fs::read_dir("docs/images").unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.len() <= 40 * 1024);
        assert!(text.contains("<title>") && text.contains("<desc>"));
        for bad in [
            "<script",
            "onload",
            "onclick",
            "href",
            "<image",
            "@font-face",
            "http://",
            "https://",
        ] {
            assert!(
                !text.contains(bad) || bad == "http://" && text.matches("http://").count() == 1,
                "{bad}"
            );
        }
        for size in text.split("font-size=\"").skip(1) {
            let n: u32 = size.split('"').next().unwrap().parse().unwrap();
            assert!(n >= 12);
        }
        let name = path.file_name().unwrap().to_str().unwrap();
        assert!(page.contains(&format!("](../images/{name})")));
        found += 1;
    }
    assert!((1..=4).contains(&found));
}
