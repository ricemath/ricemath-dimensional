//! Overview page checks: worked example, anchors, drawings.

use ricemath_dimensional::reynolds;
use std::process::Command;

mod tool_present;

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
    let topics = intro
        .split("**Main topics:**")
        .nth(1)
        .unwrap()
        .split("**Worked example:**")
        .next()
        .unwrap();
    let topics: Vec<_> = topics
        .lines()
        .filter(|line| line.starts_with("- "))
        .collect();
    assert_eq!(topics.len(), 10);
    for topic in topics {
        assert_eq!(topic.matches("https://en.wikipedia.org/wiki/").count(), 1);
        let anchor = topic
            .split("](#")
            .nth(1)
            .unwrap()
            .split(')')
            .next()
            .unwrap();
        assert!(page.lines().any(|line| {
            line.starts_with("## ")
                && line
                    .trim_start_matches("## ")
                    .to_lowercase()
                    .replace(' ', "-")
                    == anchor
        }));
    }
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
    let glossary = page
        .split("## Words to know\n")
        .nth(1)
        .unwrap()
        .split("## How the parts fit together")
        .next()
        .unwrap();
    for definition in glossary.lines().filter(|line| line.starts_with("- **")) {
        assert!(
            definition.contains("https://en.wikipedia.org/wiki/"),
            "{definition}"
        );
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

#[test]
fn drawings_have_valid_xml_and_readable_contrast() {
    // Given both backgrounds, when SVG elements are inspected, then labels and lines stay legible.
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let status = Command::new("python3")
        .args(["-I", "-c", r"
import re
from pathlib import Path
from xml.etree import ElementTree as ET

def luminance(color):
    channels = [int(color[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    linear = [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in channels]
    return sum(x * weight for x, weight in zip(linear, (0.2126, 0.7152, 0.0722)))

def contrast(a, b):
    hi, lo = sorted((luminance(a), luminance(b)), reverse=True)
    return (hi + 0.05) / (lo + 0.05)

page = Path('docs/pages/functions.md').read_text()
namespace = '{http://www.w3.org/2000/svg}'
for path in Path('docs/images').glob('*.svg'):
    data = path.read_bytes()
    assert b'<!DOCTYPE' not in data and b'<!ENTITY' not in data
    root = ET.fromstring(data)
    assert root.tag == namespace + 'svg'
    for tag in ('title', 'desc'):
        assert root.find(namespace + tag).text.strip()
    assert re.search(r'!\[[^\]\n]+\]\(\.\./images/' + re.escape(path.name) + r'\)', page)
    for element in root.iter():
        tag = element.tag.removeprefix(namespace)
        assert tag in ('svg', 'title', 'desc', 'defs', 'marker', 'path', 'rect', 'text', 'line')
        for key, value in element.attrib.items():
            assert not key.lower().startswith('on') and 'href' not in key.lower()
            assert not any(token in value.lower() for token in ('javascript:', 'data:', 'http:', 'https:', '@font-face'))
            if 'url(' in value:
                assert re.fullmatch(r'url\(#[A-Za-z][\w-]*\)', value)
        if tag == 'text':
            assert float(element.attrib['font-size']) >= 12
            assert contrast(element.attrib['fill'], '#eef4fb') >= 4.5
        if tag in ('line', 'rect'):
            assert float(element.attrib['stroke-width']) >= 2
            for background in ('#ffffff', '#111111', '#eef4fb'):
                assert contrast(element.attrib['stroke'], background) >= 3
    if path.name == 'worked-example-reynolds.svg':
        assert '100000, unit 1' in ''.join(root.itertext())
        assert 'illustration not to scale' in root.find(namespace + 'desc').text
"])
        .status()
        .expect("inspect SVG XML and contrast");
    assert!(status.success());
}

#[test]
fn overview_links_reach_relevant_articles() {
    // The check needs live Wikipedia access; the offline gate runs it only when OVERVIEW_LIVE_LINKS is set.
    if std::env::var_os("OVERVIEW_LIVE_LINKS").is_none() {
        return;
    }
    // Given the reading links, when fetched with redirects, then English articles match their topics.
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let status = Command::new("python3")
        .args(["-I", "-c", r"
import concurrent.futures
import html
import re
import urllib.parse
import urllib.request
from pathlib import Path

page = Path('docs/pages/functions.md').read_text().split('## Flow\n')[0]
links = sorted(set(re.findall(r'https://en\.wikipedia\.org/wiki/(?:[^\s()]|\([^()\s]*\))+', page)))
assert links

def check(url):
    request = urllib.request.Request(url, headers={'User-Agent': 'ricemath-dimensional-doc-check/0.1'})
    with urllib.request.urlopen(request, timeout=5) as response:
        assert response.status == 200, url
        final = urllib.parse.urlsplit(response.url)
        assert final.hostname == 'en.wikipedia.org' and final.path.startswith('/wiki/'), url
        body = response.read(4 * 1024 * 1024).decode('utf-8')
    title = re.search(r'<title>(.*?)</title>', body, re.S).group(1)
    expected = urllib.parse.unquote(urllib.parse.urlsplit(url).path.removeprefix('/wiki/')).replace('_', ' ')
    assert expected.casefold() in html.unescape(title).casefold(), (url, title)
    print(url, '->', response.url, ':', html.unescape(title))

with concurrent.futures.ThreadPoolExecutor(max_workers=16) as pool:
    list(pool.map(check, links))
"])
        .status()
        .expect("check Wikipedia reading links");
    assert!(status.success());
}
