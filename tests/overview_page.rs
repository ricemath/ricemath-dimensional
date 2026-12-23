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
    let task_list = tasks.split("**What you can do with it:**").nth(1).unwrap();
    assert!(
        (3..=8).contains(
            &task_list
                .lines()
                .filter(|line| line.starts_with("- "))
                .count()
        )
    );
    let fit = page.find("## How the parts fit together").unwrap();
    assert!(page.find("## Words to know").unwrap() < fit);
}

#[test]
fn glossary_terms_have_first_use_definitions() {
    // Given the overview, when read before the glossary, then new terms have hover definitions.
    let page = page();
    let overview = page.split("## Words to know").next().unwrap();
    for term in [
        "units",
        "independent",
        "dimensionless number",
        "density",
        "viscosity",
    ] {
        let first = overview.find(term).unwrap();
        let preceding = overview.get(..first).unwrap();
        let open = preceding.rfind("<abbr title=\"").expect("first-use hover");
        assert!(
            !preceding.get(open..).unwrap().contains("</abbr>"),
            "{term}"
        );
        assert!(overview.get(first..).unwrap().contains("</abbr>"));
    }
}

#[test]
fn group_map_explains_compatible_inputs_and_alternatives() {
    // Given the glossary, when its next section is read, then it maps groups and their data flow.
    let page = page();
    let glossary = page.split("## Words to know\n").nth(1).unwrap();
    assert_eq!(
        glossary.split("\n## ").nth(1).unwrap().lines().next(),
        Some("How the parts fit together")
    );
    let map = glossary
        .split("## How the parts fit together\n")
        .nth(1)
        .unwrap()
        .split("## Flow\n")
        .next()
        .unwrap();
    for label in [
        "Groups",
        "Named numbers",
        "Call order",
        "Outputs used as inputs",
        "Dimensions as inputs",
        "Alternatives",
    ] {
        assert!(map.contains(&format!("**{label}:**")));
    }
    for function in [
        "parse_dimension",
        "rank",
        "pi_groups",
        "pi_value",
        "prototype_value",
        "format_dimension",
        "reynolds",
        "reynolds_kinematic",
    ] {
        assert!(map.contains(&format!("](#{function})")));
    }
    let drawing = std::fs::read_to_string("docs/images/function-groups-call-order.svg").unwrap();
    assert!(drawing.contains("Both value functions read the pi group powers"));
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
