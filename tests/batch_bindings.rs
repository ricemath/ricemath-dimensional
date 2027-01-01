//! Given the Python package and C library, batch buffers preserve scalar bits and errors.
use std::path::Path;
use std::process::Command;

const SCRIPT: &str = r"
import array, ctypes, importlib.util, inspect, math, runpy, struct
from pathlib import Path
import pyrmathdimensional as dim
# Both generators must preserve batch signatures and the number-form overloads.
stub = Path('python/pyrmathdimensional/__init__.pyi').read_text()
stubs = runpy.run_path('tools/gen_python_stubs.py')
forms = runpy.run_path('tools/gen_python_forms.py')
assert stubs['generate'](stub) == stub
assert forms['stub_text'](stub, forms['rows']()) == stub
for name in ('reynolds', 'mach', 'prandtl', 'nusselt'):
    assert f'def {name}_batch(' in stub and f'def {name}_ratio(' in stub
from pyrmathdimensional import _native
for name, count in [('reynolds', 4), ('mach', 2), ('prandtl', 3), ('nusselt', 3)]:
    batch, scalar = getattr(dim, name + '_batch'), getattr(dim, name)
    assert len(inspect.signature(batch).parameters) == count
    for n in (0, 1, 64, 65):
        columns = [array.array('d', (0.5 + i * 0.375 + j for i in range(n))) for j in range(count)]
        for make in (lambda x: x, memoryview, lambda x: x.tobytes(), lambda x: bytearray(x.tobytes()), lambda x: (ctypes.c_double * len(x))(*x), lambda x: memoryview(x)[::-1]):
            given = [make(x) for x in columns]
            values, failure = batch(*given)
            assert isinstance(values, array.array) and values.typecode == 'd'
            assert failure is None and len(values) == n
            expected_columns = [list(x)[::-1] if isinstance(given[0], memoryview) and given[0].strides == (-8,) else list(x) for x in columns]
            for i, result in enumerate(values):
                expected = scalar(*(x[i] for x in expected_columns))
                assert struct.pack('d', result) == struct.pack('d', expected)
    columns = [array.array('d', [1.25] * 65) for _ in range(count)]
    for bad in (-1.0, float('inf'), float('nan')):
        columns[-1][40] = bad
        columns[-1][50] = bad
        values, failure = batch(*columns)
        index, error = failure
        assert index == 40 and isinstance(error, dim.DimensionalError)
        try:
            scalar(*(x[40] for x in columns))
        except dim.DimensionalError as expected:
            assert (error.name, error.reason) == (expected.name, expected.reason)
        else:
            raise AssertionError('scalar must reject invalid input')
        assert math.isnan(values[40]) and math.isnan(values[50])
        assert values[64] == scalar(*(x[64] for x in columns))
    columns[-1] = array.array('d', [1.0])
    try:
        batch(*columns)
    except dim.InvalidInputError:
        pass
    else:
        raise AssertionError('unequal lengths must fail')
    for bad in (array.array('i', [1, 2]), b'x', None, 'text'):
        try:
            batch(*([bad] * count))
        except (TypeError, ValueError):
            pass
        else:
            raise AssertionError('invalid buffer accepted')
    assert name + '_batch' in _native.PROTOTYPES
    columns = [array.array('d', [0.0, 2.0**-500, 2.0**500, 1.25])]
    columns += [array.array('d', [1.0, 2.0**500, 2.0**-500, 1.25]) for _ in range(count - 1)]
    values, failure = batch(*columns)
    for i, value in enumerate(values):
        try:
            expected = scalar(*(column[i] for column in columns))
        except dim.DimensionalError:
            assert math.isnan(value)
            assert failure is not None and failure[0] <= i
        else:
            assert struct.pack('d', value) == struct.pack('d', expected)
native_path = Path('python/pyo3/target/debug/lib_native_pyo3.so')
if native_path.exists():
    spec = importlib.util.spec_from_file_location('pyrmathdimensional._native_pyo3', native_path)
    native = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(native)
    hybrid = dim._public(native)
    for name, count in [('reynolds', 4), ('mach', 2), ('prandtl', 3), ('nusselt', 3)]:
        batch = hybrid[name + '_batch']
        columns = [array.array('d', [-1.0, 2.0])]
        columns += [array.array('d', [1.0, 1.0]) for _ in range(count - 1)]
        values, failure = batch(*columns)
        assert failure[0] == 0 and isinstance(failure[1], native.InvalidInputError)
        assert math.isnan(values[0]) and values[1] == 2.0
        try:
            hybrid[name](*(column[0] for column in columns))
        except native.InvalidInputError as expected:
            assert (failure[1].name, failure[1].reason) == (expected.name, expected.reason)
        else:
            raise AssertionError('native scalar must reject invalid input')
        assert batch(*([array.array('d')] * count)) == (array.array('d'), None)
        columns[-1] = array.array('d', [1.0])
        try:
            batch(*columns)
        except native.InvalidInputError:
            pass
        else:
            raise AssertionError('unequal lengths must raise the active backend error')
print('four Python batch calls: buffers, bits, errors, lengths PASS')
";

#[test]
fn python_batch_buffers_and_errors() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("python/pyrmathdimensional").is_dir() {
        println!("Python folder absent; binding test skipped");
        return;
    }

    let result = Command::new("python3")
        .args(["-c", SCRIPT])
        .current_dir(root)
        .env("PYTHONPATH", root.join("python"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env(
            "RICEMATH_DIMENSIONAL_LIB",
            root.join("target/release/libricemath_dimensional_capi.so"),
        )
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
