# Worked examples

These examples use test numbers in coherent units and show how the results help compare measurements.

## Compare flow in a pipe

A pipe carries fluid with density 1000 kg/m³ at 2 m/s. Its width is 0.05 m and its dynamic viscosity is 0.001 Pa·s.

```rust
use ricemath_dimensional::reynolds;

let re = reynolds(1000.0_f64, 2.0, 0.05, 0.001)?;
println!("Re = {re:.0} (unit 1)");
```

```python
import pyrmathdimensional as dim

re = dim.reynolds(1000.0, 2.0, 0.05, 0.001)
print(f"Re = {re:.0} (unit 1)")
```

```text
Re = 100000 (unit 1)
```

This lets you compare flows with different pipe sizes and speeds.

## Compare heat and motion

A fluid has heat capacity 4 J/(kg·K), dynamic viscosity 2 Pa·s and thermal conductivity 8 W/(m·K).

```rust
use ricemath_dimensional::prandtl;

let pr = prandtl(4.0_f64, 2.0, 8.0)?;
println!("Pr = {pr:.1} (unit 1)");
```

```python
import pyrmathdimensional as dim

pr = dim.prandtl(4.0, 2.0, 8.0)
print(f"Pr = {pr:.1f} (unit 1)")
```

```text
Pr = 1.0 (unit 1)
```

This compares how quickly heat spreads with how quickly momentum spreads.

## Find a unitless combination

Three measurements are length L in m, time t in s and speed v in m/s.

```rust
use ricemath_dimensional::{Dimension, MAX_VARIABLES, nullspace_basis, rank};

let variables = [Dimension::LENGTH, Dimension::TIME, Dimension::SPEED];
let r = rank(&variables)?;
let mut groups = [[0_i64; MAX_VARIABLES]; 1];
nullspace_basis(&variables, &mut groups)?;
println!("rank = {r}; powers = {:?}", &groups[0][..variables.len()]);
```

```python
import pyrmathdimensional as dim

variables = [(0, 1, 0, 0, 0, 0, 0), (0, 0, 1, 0, 0, 0, 0), (0, 1, -1, 0, 0, 0, 0)]
r = dim.rank(variables)
group = dim.nullspace_basis(variables, 1)[0]
print(f"rank = {r}; powers = {list(group)}")
```

```text
rank = 2; powers = [-1, 1, 1]
```

The powers make L⁻¹ t v unitless, so you can compare this combination across scaled tests.
