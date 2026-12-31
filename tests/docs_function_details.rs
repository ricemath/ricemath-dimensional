//! Function explanations and navigation stay useful across the complete API.

mod tool_present;

fn sections(page: &str) -> Vec<(&str, &str)> {
    page.split("\n### ")
        .skip(1)
        .map(|section| section.split_once('\n').unwrap())
        // Uncertainty forms have short sections of their own.
        .filter(|(name, _)| {
            !name.ends_with("_u")
                && !name.ends_with("_propagate")
                && !name.starts_with("Measured::")
        })
        .collect()
}

fn field<'a>(body: &'a str, label: &str) -> &'a str {
    body.split_once(&format!("**{label}:**"))
        .unwrap_or_else(|| panic!("missing {label}"))
        .1
        .trim_start()
        .split("\n\n")
        .next()
        .unwrap()
}

fn sentences(text: &str) -> usize {
    // Link destinations contain dots; count only punctuation in visible prose.
    let mut visible = String::new();
    let mut destination = false;
    let mut previous = ' ';
    for ch in text.chars() {
        if previous == ']' && ch == '(' {
            destination = true;
        } else if destination && ch == ')' {
            destination = false;
        } else if !destination {
            visible.push(ch);
        }
        previous = ch;
    }
    visible.matches(". ").count() + usize::from(visible.ends_with('.'))
}

#[test]
fn every_function_explains_its_result_method_and_related_calls() {
    // Given every public function, when its section is read, then explanations precede its contract.
    let page = std::fs::read_to_string("docs/pages/functions.md").unwrap();
    let sections = sections(&page);
    assert!(sections.len() >= 80);
    for (name, body) in &sections {
        let mut previous = 0;
        for label in [
            "In plain words",
            "More detail",
            "How it fits",
            "Inputs",
            "Result",
            "It fails when",
            "Method",
        ] {
            let position = body.find(&format!("**{label}:**")).unwrap_or_else(|| {
                panic!("{name}: missing {label}");
            });
            assert!(position >= previous, "{name}: misplaced {label}");
            assert_eq!(body.matches(&format!("**{label}:**")).count(), 1);
            previous = position;
        }
        let detail = field(body, "More detail");
        assert!((2..=6).contains(&sentences(detail)), "{name}: {detail}");
        assert!(detail.contains("https://en.wikipedia.org/wiki/"), "{name}");
        let fit = field(body, "How it fits");
        assert!((1..=3).contains(&sentences(fit)), "{name}: {fit}");
        let anchors: Vec<_> = fit
            .split("](#")
            .skip(1)
            .map(|part| part.split(')').next().unwrap())
            .collect();
        assert!(!anchors.is_empty(), "{name}: no related function");
        for anchor in anchors {
            assert!(
                sections.iter().any(|(other, _)| {
                    other != name && other.to_lowercase().replace(':', "") == anchor
                }),
                "{name}: invalid related function #{anchor}"
            );
        }
    }
}

#[test]
fn explanation_terms_have_glossary_definitions_and_links() {
    // Given computation terms, when the glossary is read first, then each has a definition and article.
    let page = std::fs::read_to_string("docs/pages/functions.md").unwrap();
    let glossary = page
        .split("## Words to know\n")
        .nth(1)
        .unwrap()
        .split("\n## ")
        .next()
        .unwrap();
    for term in [
        "Gauss–Jordan elimination",
        "Greatest common divisor",
        "Least common multiple",
        "Mantissa",
        "Half-integer",
        "Underflow",
        "Rounding",
        "Square root",
        "Linear search",
        "Token",
        "Sign bit",
        "Free column",
    ] {
        let definition = glossary
            .lines()
            .find(|line| line.starts_with(&format!("- **{term}:**")))
            .unwrap_or_else(|| panic!("missing glossary term {term}"));
        assert!(
            definition.contains("https://en.wikipedia.org/wiki/"),
            "{term}"
        );
        assert!(definition.contains(". Read more:"), "{term}");
    }
}

#[test]
fn explanation_sentence_counter_ignores_article_urls() {
    // Given article URLs and invalid lengths, when counted, then only visible sentences count.
    assert_eq!(
        sentences("Read [this](https://en.wikipedia.org/wiki/Fraction). Then add."),
        2
    );
    assert_eq!(sentences("One sentence."), 1);
    assert_eq!(sentences("No final stop"), 0);
}

#[test]
fn function_links_reach_english_articles() {
    // The offline gate checks structure; set FUNCTION_LIVE_LINKS for the HTTP verification.
    if std::env::var_os("FUNCTION_LIVE_LINKS").is_none() {
        return;
    }
    // Given all reading links, when redirects are followed, then each reaches a nonempty English article.
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let status = std::process::Command::new("python3")
        .args(["-I", "-c", r"
import concurrent.futures
import html
import re
import urllib.parse
import urllib.request
from pathlib import Path

page = Path('docs/pages/functions.md').read_text()
# Generated forms inherit their plain function documentation.
page += '\n'.join(path.read_text() for path in Path('src').rglob('*.rs') if path.parent.name != 'generated')
links = sorted(set(re.findall(r'https://en\.wikipedia\.org/wiki/(?:[^\s()]|\([^()\s]*\))+', page)))
assert links

def check(url):
    request = urllib.request.Request(url, headers={'User-Agent': 'ricemath-dimensional-doc-check/0.1'})
    with urllib.request.urlopen(request, timeout=3) as response:
        assert response.status == 200, url
        final = urllib.parse.urlsplit(response.url)
        assert final.hostname == 'en.wikipedia.org' and final.path.startswith('/wiki/'), url
        body = response.read(2 * 1024 * 1024).decode('utf-8')
    assert re.search(r'<title>.+?</title>', body, re.S), url
    assert 'Wikipedia does not have an article with this exact name' not in body, url
    assert 'mw-parser-output' in body, url
    visible = html.unescape(re.sub(r'<[^>]+>', ' ', body)).casefold()
    subject = urllib.parse.unquote(urllib.parse.urlsplit(url).path.removeprefix('/wiki/'))
    terms = [term.casefold() for term in re.findall(r'[^\W_]+', subject) if len(term) > 2]
    assert terms and all(term in visible for term in terms), (url, 'topic absent from article')
    print(url, '->', response.url, ': HTTP 200')

def checked(url):
    try:
        check(url)
    except (AssertionError, OSError, ValueError) as error:
        print(url, ': FAILED:', error, flush=True)
        return False
    return True

with concurrent.futures.ThreadPoolExecutor(max_workers=16) as pool:
    results = list(pool.map(checked, links))
assert all(results), 'one or more reading links failed'

"])
        .status()
        .unwrap();
    assert!(status.success());
}
