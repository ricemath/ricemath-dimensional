# pyrmdimensional

`pyrmdimensional` is the Python package of
[ricemath-dimensional](https://github.com/ricemath/ricemath-dimensional-rust): dimensionless numbers,
dimension algebra and Buckingham pi groups. The wheel holds the C library of the Rust crate and calls it
through `ctypes`; the package has no runtime dependency.

```sh
pip install pyrmdimensional
```

```python
import pyrmdimensional
```

See `docs/python.md` in the repository for the API.
