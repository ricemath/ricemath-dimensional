import RiceMathDimensional

let re = try reynolds(rho: 998.2, v: 1.5, l: 0.05, mu: 0.001002)
print("Reynolds number: \(re)")
do {
    _ = try reynolds(rho: -1.0, v: 1.5, l: 0.05, mu: 0.001002)
} catch let error as DimensionalError {
    print("kind: \(error.kind)")
    print("field: \(error.field)")
    print("reason: \(error.reason)")
}
let result = try reynolds(
    rho: Measured(998.2), v: Measured(1.5, stdDev: 0.03), l: Measured(0.05),
    mu: Measured(0.001002))
print("value: \(result.value)")
print("stdDev: \(result.stdDev)")
print("note: \(result.note)")
