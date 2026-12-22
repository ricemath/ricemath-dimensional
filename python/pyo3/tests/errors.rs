//! Parity of the exception classes with `python/pyrmathdimensional/_errors.py` and the map from a
//! core error to a class. The text of `_errors.py` is read as data.

#[path = "../src/errors.rs"]
mod errors;

use std::path::PathBuf;
use std::process::Command;

use errors::{CLASSES, FIELDS, KIND_NAMES, OPTIONAL_FIELDS, Raised, raised};
use ricemath_dimensional::Error;
use ricemath_dimensional_capi::{error_code, fault_of};

/// The text of `python/pyrmathdimensional/_errors.py`.
fn errors_py() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../pyrmathdimensional/_errors.py");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The class names of `_CLASSES` in `_errors.py`, in order.
fn class_order(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.starts_with("_CLASSES"))
        .filter_map(|l| l.split_once('[').and_then(|(_, r)| r.split_once(']')))
        .flat_map(|(inner, _)| inner.split(',').map(|n| n.trim().to_string()))
        .collect()
}

/// The bases of `name` in `_errors.py`, from `class name(bases)` or `type("name", (bases), {})`.
fn bases_of(text: &str, name: &str) -> Vec<String> {
    let class = format!("class {name}(");
    let made = format!("{name} = type(\"{name}\", (");
    let inner = text.lines().find_map(|l| {
        l.strip_prefix(&class)
            .and_then(|r| r.split_once(')'))
            .or_else(|| l.strip_prefix(&made).and_then(|r| r.split_once(')')))
    });
    let (inner, _) = inner.unwrap_or_else(|| panic!("no class {name}"));
    inner
        .split(',')
        .map(str::trim)
        .filter(|b| !b.is_empty())
        .map(String::from)
        .collect()
}

/// The text of a NUL-terminated C char array of the detail struct.
fn text(chars: &[core::ffi::c_char]) -> String {
    let bytes: Vec<u8> = chars
        .iter()
        .map(|c| u8::from_ne_bytes(c.to_ne_bytes()))
        .take_while(|b| *b != 0)
        .collect();
    String::from_utf8(bytes).unwrap_or_else(|e| panic!("{e}"))
}

/// Sample core errors of each kind that the C layer maps to a class.
fn samples() -> [Error; 3] {
    [
        Error::InvalidInput {
            name: "rho",
            reason: "must be finite and greater than 0",
        },
        Error::InvalidInput {
            name: "divisor",
            reason: "must not be 0",
        },
        Error::NoValue {
            reason: "the result is not a finite value of the type",
        },
    ]
}

#[test]
fn class_parity() {
    let text = errors_py();
    let order = class_order(&text);
    let names: Vec<&str> = CLASSES.iter().map(|c| c.name).collect();
    assert_eq!(order, names, "names and status numbers (order of _CLASSES)");
    for (status, spec) in CLASSES.iter().enumerate() {
        assert_eq!(usize::from(spec.status), status);
        assert_eq!(
            bases_of(&text, spec.name),
            spec.bases,
            "bases of {}",
            spec.name
        );
    }
    for field in FIELDS {
        assert!(text.contains(&format!("self.{field}")), "field {field}");
    }
    let optional = format!("fields = \"{}\"", OPTIONAL_FIELDS.join(" "));
    assert!(text.contains(&optional), "{optional}");
    let kinds = format!(
        "\"ErrorKind\", \"{}\"",
        KIND_NAMES.map(str::to_uppercase).join(" ")
    );
    assert!(text.contains(&kinds), "{kinds}");
    assert!(text.contains("raise _CLASSES[min(code & 255, 5)](code, detail)"));
    assert!(text.contains("super().__init__(f\"{self.kind_name}: {self.name}: {self.reason}\")"));
}

#[test]
fn kind_names_equal_the_c_library() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../capi/src/lib.rs");
    let capi = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}"));
    for (status, name) in KIND_NAMES.iter().enumerate() {
        assert!(capi.contains(&format!("{status} => c\"{name}\"")), "{name}");
    }
}

#[test]
fn status_to_class_mapping() {
    for e in samples() {
        let got: Raised = raised(&e);
        let status = error_code(&e, &["rho", "den"]) & 255;
        let want = CLASSES
            .iter()
            .find(|c| i32::from(c.status) == status.min(5));
        assert_eq!(Some(&got.class), want, "{e:?}");
        let detail = fault_of(&e, &["rho"]).detail();
        let (field, reason) = (text(&detail.field), text(&detail.reason));
        assert_eq!(
            (got.field, got.reason),
            (field.as_str(), reason.as_str()),
            "{e:?}"
        );
        let kind = KIND_NAMES
            .get(usize::try_from(status).unwrap_or(5))
            .copied();
        let want = format!("{}: {}: {}", kind.unwrap_or(""), field, reason);
        assert_eq!(got.message(), want);
        assert_eq!(got.kind_name(), kind.unwrap_or(""));
    }
}

/// Builds the module with the cargo that runs this test and gives the path of the artifact
/// that cargo reports (so the test never loads a stale file).
fn built_module() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let out = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "--locked",
            "--message-format=json",
            "--manifest-path",
        ])
        .arg(&manifest)
        .output()
        .unwrap_or_else(|e| panic!("cargo did not run: {e}"));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let path = stdout
        .split('"')
        .find(|part| part.ends_with("lib_native_pyo3.so"))
        .map(PathBuf::from);
    path.unwrap_or_else(|| panic!("cargo reports no lib_native_pyo3.so"))
}

/// The Python check of the built module: classes, bases, fields, status numbers and the map.
const CHECK: &str = r#"
import importlib.util, json, sys
spec = importlib.util.spec_from_file_location("pyrmathdimensional._native_pyo3", sys.argv[1])
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
want = json.loads(sys.argv[2])
for name, bases, status in want["classes"]:
    cls = getattr(m, name)
    assert cls.__name__ == name and m.ERRORS[name] is cls, name
    assert [b.__name__ for b in cls.__bases__] == bases, (name, cls.__bases__)
    assert m.STATUS[name] == status, name
assert list(m.FIELDS) == want["fields"] and list(m.OPTIONAL_FIELDS) == want["optional"]
for kind, cls, message in want["raised"]:
    try:
        m._raise_sample(kind)
    except m.DimensionalError as e:
        assert type(e).__name__ == cls and str(e) == message, (kind, e)
        assert all(hasattr(e, f) for f in want["fields"]), e
        assert e.status == kind and e.position is None
    else:
        raise AssertionError(kind)
print("ok")
"#;

#[test]
fn built_module_classes_and_map() {
    if let Err(error) = Command::new("python3").args(["-I", "-c", ""]).output() {
        println!("SKIPPED: the built module check needs python3: {error}");
        return;
    }
    let path = built_module();
    assert!(
        path.exists(),
        "{} is built before the tests",
        path.display()
    );
    let quote = |items: &[&str]| -> String {
        let quoted: Vec<String> = items.iter().map(|s| format!("\"{s}\"")).collect();
        format!("[{}]", quoted.join(","))
    };
    let classes: Vec<String> = CLASSES
        .iter()
        .map(|c| format!("[\"{}\",{},{}]", c.name, quote(c.bases), c.status))
        .collect();
    let raised: Vec<String> = [
        Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        },
        Error::NoValue {
            reason: "the result is not a finite value of the type",
        },
    ]
    .iter()
    .map(|e| {
        let r = raised(e);
        format!(
            "[{},\"{}\",\"{}\"]",
            r.class.status,
            r.class.name,
            r.message()
        )
    })
    .collect();
    let want = format!(
        "{{\"classes\":[{}],\"fields\":{},\"optional\":{},\"raised\":[{}]}}",
        classes.join(","),
        quote(&FIELDS),
        quote(&OPTIONAL_FIELDS),
        raised.join(",")
    );
    let out = Command::new("python3")
        .args(["-I", "-c", CHECK])
        .arg(&path)
        .arg(&want)
        .output()
        .unwrap_or_else(|e| panic!("python3 did not run: {e}"));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "ok");
}
