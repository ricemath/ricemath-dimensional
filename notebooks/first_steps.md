# First steps with dimensional analysis

This library helps you compare flows and heat transfer.
It computes numbers whose units cancel and finds Buckingham pi groups.
Use one coherent unit system, such as SI. The library does not convert units.
These are test numbers, not material property data.

```python
%pip install -q pyrmathdimensional==0.1.2
import pyrmathdimensional as dim
```

## Find a pi group

Start with [the Buckingham pi guide](../docs/guide/buckingham-pi-groups.md).
Take area in m² and length in m. Give dimensions, not measured values.
The group is length divided by the square root of area. Its unit is 1.

```python
variables = [dim.parse_dimension("L^2"), dim.parse_dimension("L")]
repeating = dim.default_repeating(variables, 1)
groups = dim.pi_groups(variables, repeating, 1)
print("Repeating indices:", repeating)
[str(exponent) for exponent in groups[0]]
```

## Compare flow numbers

Use [the flow guide](../docs/guide/reynolds-mach-and-flow-numbers.md).
Density is 2 kg/m³, speed is 3 m/s, length is 4 m, and dynamic viscosity is 2 Pa s.
The sound speed is 4 m/s. Kinematic viscosity is dynamic viscosity divided by density, in m²/s.
Reynolds and Mach numbers both have unit 1.

```python
density, speed, length, viscosity, sound_speed = 2.0, 3.0, 4.0, 2.0, 4.0
re = dim.reynolds(density, speed, length, viscosity)
re_kinematic = dim.reynolds_kinematic(speed, length, viscosity / density)
ma = dim.mach(speed, sound_speed)
print(re)
print(re_kinematic)
ma
```

## Compare heat transfer numbers

Use [the heat transfer guide](../docs/guide/heat-transfer-and-convection-numbers.md).
The heat transfer coefficient is 3 W/(m² K) and length is 2 m.
Fluid conductivity is 4 W/(m K). Solid conductivity is 8 W/(m K).
For Grashof, use acceleration 2 m/s², expansion coefficient 1 K⁻¹,
temperature difference -4 K, length 2 m, and kinematic viscosity 4 m²/s.
Nusselt, Biot and Grashof numbers all have unit 1. Grashof keeps the sign of the temperature difference.

```python
nu = dim.nusselt(3.0, 2.0, 4.0)
bi = dim.biot(3.0, 2.0, 8.0)
gr = dim.grashof(2.0, 1.0, -4.0, 2.0, 4.0)
print(nu)
print(bi)
gr
```

## Carry an uncertainty

Read [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).
Give the speed as 3 m/s with standard deviation 0.03 m/s. Keep the other flow inputs exact.
The helper below carries `nominal` and `std_dev` and supports arithmetic for this one uncertain input.
No extra package is needed. Use a full uncertainty type when several inputs share errors.
The output standard deviation is a first-order estimate, in unit 1.

```python
class Measured:
    """One independent measurement, with arithmetic for this example."""

    def __init__(self, nominal, std_dev):
        self.nominal = nominal
        self.std_dev = std_dev

    def __sub__(self, offset):
        return Measured(self.nominal - offset, self.std_dev)

    def __rmul__(self, factor):
        return Measured(factor * self.nominal, abs(factor) * self.std_dev)

    def __radd__(self, offset):
        return Measured(offset + self.nominal, self.std_dev)

measured_speed = Measured(3.0, 0.03)
measured_re = dim.reynolds(density, measured_speed, length, viscosity)
print("Reynolds:", measured_re.nominal)
print("Standard deviation:", measured_re.std_dev)
```

## Read an error

A viscosity of 0 Pa s is invalid. Catch `InvalidInputError`.
Read `name` to find the input and `reason` to find its limit. Use a positive viscosity to repair it.

```python
try:
    dim.reynolds(density, speed, length, 0.0)
except dim.InvalidInputError as error:
    print(error.name, error.reason)
```

## Make a table

Keep density at 2 kg/m³, length at 4 m and viscosity at 2 Pa s.
Change speed from 1 to 3 m/s. Reynolds has unit 1.
An optional plot uses matplotlib when it is installed. It prints nothing and saves no picture.

```python
speeds = [1.0, 2.0, 3.0]
reynolds_values = []
print("speed (m/s) | Reynolds (1)")
for v in speeds:
    value = dim.reynolds(density, v, length, viscosity)
    reynolds_values.append(value)
    print(f"{v:.1f} | {value:.1f}")
try:
    import matplotlib
    import matplotlib.pyplot as plt
    figure, axes = plt.subplots()
    axes.plot(speeds, reynolds_values)
    axes.set(xlabel="Speed (m/s)", ylabel="Reynolds (1)")
    plt.close(figure)
except ImportError:
    pass
```

## Exercise and answer

Double the speed from 3 to 6 m/s. Keep density, length and viscosity fixed.
What happens to Reynolds? Predict the result, then run the answer below.
It doubles because speed occurs once in the numerator.

```python
dim.reynolds(density, 2 * speed, length, viscosity)
```

Read the [function page](../python/README.md#functions) for input limits and more functions.
The [Python source](https://github.com/ricemath/ricemath-dimensional/tree/main/python/pyrmathdimensional)
and [Rust source](https://github.com/ricemath/ricemath-dimensional/tree/main/src) show the implementation.
