import CRiceMathDimensional

// Calls that work on dimensions, fractions and the catalog. Each calls one C function.

typealias Int64Row = (
    Int64, Int64, Int64, Int64, Int64, Int64, Int64, Int64,
    Int64, Int64, Int64, Int64, Int64, Int64, Int64, Int64
)
typealias RationalRow = (
    rm_dimensional_rational, rm_dimensional_rational, rm_dimensional_rational,
    rm_dimensional_rational, rm_dimensional_rational, rm_dimensional_rational,
    rm_dimensional_rational, rm_dimensional_rational, rm_dimensional_rational,
    rm_dimensional_rational, rm_dimensional_rational, rm_dimensional_rational,
    rm_dimensional_rational, rm_dimensional_rational, rm_dimensional_rational,
    rm_dimensional_rational
)

private let rowLength = 16

private func cDimension(_ d: DimensionVector) -> rm_dimensional_dimension {
    let e = d.exponents
    return rm_dimensional_dimension(exponents: (e[0], e[1], e[2], e[3], e[4], e[5], e[6]))
}

private func swiftDimension(_ c: rm_dimensional_dimension) -> DimensionVector {
    DimensionVector(withUnsafeBytes(of: c.exponents) { Array($0.bindMemory(to: Int32.self)) })
}

private func cRational(_ r: Rational) -> rm_dimensional_rational {
    rm_dimensional_rational(num: r.num, den: r.den)
}

private func swiftRational(_ c: rm_dimensional_rational) -> Rational {
    Rational(num: c.num, den: c.den)
}

private func swiftNumber(_ n: rm_dimensional_number) -> NamedNumber {
    let factors = withUnsafeBytes(of: n.factors) { raw in
        Array(raw.bindMemory(to: rm_dimensional_factor.self).prefix(Int(n.factor_count)))
    }
    return NamedNumber(
        symbol: text(n.symbol), name: text(n.name), function: text(n.function),
        definition: text(n.definition), denominator: n.denominator,
        factors: factors.map {
            Factor(name: text($0.name), exponent: $0.exponent, dimension: swiftDimension($0.dimension))
        })
}

/// Reduces the exponents of the variables to the exact echelon form.
public func echelonForm(_ vars: [DimensionVector]) throws -> Echelon {
    let c = vars.map(cDimension)
    var out = rm_dimensional_echelon()
    var detail = Detail()
    try check(rm_dimensional_echelon_form(c, c.count, &out, &detail), detail)
    let all = withUnsafeBytes(of: out.entries) { Array($0.bindMemory(to: rm_dimensional_rational.self)) }
    let pivots = withUnsafeBytes(of: out.pivots) { Array($0.bindMemory(to: Int32.self)) }
    let rows = (0..<7).map { r in
        (0..<Int(out.variables)).map { swiftRational(all[r * rowLength + $0]) }
    }
    return Echelon(
        entries: rows, pivots: pivots.prefix(Int(out.rank)).map { Int($0) },
        rank: Int(out.rank), variables: Int(out.variables))
}

/// Counts the independent base dimensions of the variables.
public func rank(_ vars: [DimensionVector]) throws -> Int {
    let c = vars.map(cDimension)
    var out = 0
    var detail = Detail()
    try check(rm_dimensional_rank(c, c.count, &out, &detail), detail)
    return out
}

/// Multiplies the variables, each to its exponent, and gives the dimension of the product.
public func productDimension(_ vars: [DimensionVector], exponents: [Int64]) throws -> DimensionVector {
    let c = vars.map(cDimension)
    var out = rm_dimensional_dimension()
    var detail = Detail()
    try check(
        rm_dimensional_product_dimension(c, c.count, exponents, exponents.count, &out, &detail),
        detail)
    return swiftDimension(out)
}

/// Gives a basis of the exponent lists whose product has no dimension.
public func nullspaceBasis(_ vars: [DimensionVector]) throws -> [[Int64]] {
    let c = vars.map(cDimension)
    var buffer = [Int64](repeating: 0, count: rowLength * rowLength)
    var count = 0
    var detail = Detail()
    let code = buffer.withUnsafeMutableBytes { raw in
        rm_dimensional_nullspace_basis(
            c, c.count, raw.baseAddress!.assumingMemoryBound(to: Int64Row.self), rowLength,
            &count, &detail)
    }
    try check(code, detail)
    return (0..<count).map { r in Array(buffer[r * rowLength..<r * rowLength + vars.count]) }
}

/// Gives the positions of a default set of repeating variables.
public func defaultRepeating(_ vars: [DimensionVector]) throws -> [Int] {
    let c = vars.map(cDimension)
    var out = [Int](repeating: 0, count: rowLength)
    var count = 0
    var detail = Detail()
    try check(
        rm_dimensional_default_repeating(c, c.count, &out, out.count, &count, &detail), detail)
    return Array(out.prefix(count))
}

/// Gives the repeating variables that come first in the order that the caller prefers.
public func repeatingByPreference(_ vars: [DimensionVector], order: [Int]) throws -> [Int] {
    let c = vars.map(cDimension)
    var out = [Int](repeating: 0, count: rowLength)
    var count = 0
    var detail = Detail()
    try check(
        rm_dimensional_repeating_by_preference(
            c, c.count, order, order.count, &out, out.count, &count, &detail), detail)
    return Array(out.prefix(count))
}

/// Tells whether the chosen variables can repeat.
public func isRepeatingSet(_ vars: [DimensionVector], repeating: [Int]) throws -> Bool {
    let c = vars.map(cDimension)
    var out = 0
    var detail = Detail()
    try check(
        rm_dimensional_is_repeating_set(c, c.count, repeating, repeating.count, &out, &detail),
        detail)
    return out != 0
}

/// Gives the powers of each variable for each pi group.
public func piGroups(_ vars: [DimensionVector], repeating: [Int]) throws -> [[Rational]] {
    let c = vars.map(cDimension)
    var buffer = [rm_dimensional_rational](
        repeating: rm_dimensional_rational(num: 0, den: 1), count: rowLength * rowLength)
    var count = 0
    var detail = Detail()
    let code = buffer.withUnsafeMutableBytes { raw in
        rm_dimensional_pi_groups(
            c, c.count, repeating, repeating.count,
            raw.baseAddress!.assumingMemoryBound(to: RationalRow.self), rowLength, &count, &detail)
    }
    try check(code, detail)
    return (0..<count).map { r in
        buffer[r * rowLength..<r * rowLength + vars.count].map(swiftRational)
    }
}

/// Gives the value of a pi group for the values of the variables.
public func piValue(group: [Rational], values: [Double]) throws -> Double {
    let g = group.map(cRational)
    var out = 0.0
    var detail = Detail()
    try check(rm_dimensional_pi_value(g, g.count, values, values.count, &out, &detail), detail)
    return out
}

/// Gives the value of a pi group for the values of the variables.
public func piValue(group: [Rational], values: [Float]) throws -> Float {
    let g = group.map(cRational)
    var out: Float = 0
    var detail = Detail()
    try check(rm_dimensional_pi_value_f32(g, g.count, values, values.count, &out, &detail), detail)
    return out
}

/// Gives the value of the unknown variable of the prototype that keeps the pi group of the model.
public func prototypeValue(
    group: [Rational], model: [Double], prototype: [Double], unknown: Int
) throws -> Double {
    let g = group.map(cRational)
    var out = 0.0
    var detail = Detail()
    try check(
        rm_dimensional_prototype_value(
            g, g.count, model, model.count, prototype, prototype.count, unknown, &out, &detail),
        detail)
    return out
}

/// Gives the value of the unknown variable of the prototype that keeps the pi group of the model.
public func prototypeValue(
    group: [Rational], model: [Float], prototype: [Float], unknown: Int
) throws -> Float {
    let g = group.map(cRational)
    var out: Float = 0
    var detail = Detail()
    try check(
        rm_dimensional_prototype_value_f32(
            g, g.count, model, model.count, prototype, prototype.count, unknown, &out, &detail),
        detail)
    return out
}

/// Multiplies two dimensions.
public func dimensionProduct(_ a: DimensionVector, _ b: DimensionVector) throws -> DimensionVector {
    var x = cDimension(a)
    var y = cDimension(b)
    var out = rm_dimensional_dimension()
    var detail = Detail()
    try check(rm_dimensional_dimension_product(&x, &y, &out, &detail), detail)
    return swiftDimension(out)
}

/// Divides one dimension by another.
public func dimensionQuotient(_ a: DimensionVector, _ b: DimensionVector) throws -> DimensionVector {
    var x = cDimension(a)
    var y = cDimension(b)
    var out = rm_dimensional_dimension()
    var detail = Detail()
    try check(rm_dimensional_dimension_quotient(&x, &y, &out, &detail), detail)
    return swiftDimension(out)
}

/// Raises a dimension to an integer power.
public func dimensionPower(_ a: DimensionVector, _ k: Int32) throws -> DimensionVector {
    var x = cDimension(a)
    var out = rm_dimensional_dimension()
    var detail = Detail()
    try check(rm_dimensional_dimension_power(&x, k, &out, &detail), detail)
    return swiftDimension(out)
}

/// Makes a fraction in lowest terms.
public func rationalNew(num: Int64, den: Int64) throws -> Rational {
    var out = rm_dimensional_rational()
    var detail = Detail()
    try check(rm_dimensional_rational_new(num, den, &out, &detail), detail)
    return swiftRational(out)
}

private func binary(
    _ a: Rational, _ b: Rational,
    _ call: (
        UnsafePointer<rm_dimensional_rational>, UnsafePointer<rm_dimensional_rational>,
        UnsafeMutablePointer<rm_dimensional_rational>, UnsafeMutablePointer<Detail>
    ) -> Int32
) throws -> Rational {
    var x = cRational(a)
    var y = cRational(b)
    var out = rm_dimensional_rational()
    var detail = Detail()
    try check(call(&x, &y, &out, &detail), detail)
    return swiftRational(out)
}

/// Adds two fractions and checks for overflow.
public func rationalCheckedAdd(_ a: Rational, _ b: Rational) throws -> Rational {
    try binary(a, b) { rm_dimensional_rational_checked_add($0, $1, $2, $3) }
}

/// Subtracts two fractions and checks for overflow.
public func rationalCheckedSub(_ a: Rational, _ b: Rational) throws -> Rational {
    try binary(a, b) { rm_dimensional_rational_checked_sub($0, $1, $2, $3) }
}

/// Multiplies two fractions and checks for overflow.
public func rationalCheckedMul(_ a: Rational, _ b: Rational) throws -> Rational {
    try binary(a, b) { rm_dimensional_rational_checked_mul($0, $1, $2, $3) }
}

/// Divides two fractions and checks for overflow.
public func rationalCheckedDiv(_ a: Rational, _ b: Rational) throws -> Rational {
    try binary(a, b) { rm_dimensional_rational_checked_div($0, $1, $2, $3) }
}

/// Changes the sign of a fraction and checks for overflow.
public func rationalCheckedNeg(_ a: Rational) throws -> Rational {
    var x = cRational(a)
    var out = rm_dimensional_rational()
    var detail = Detail()
    try check(rm_dimensional_rational_checked_neg(&x, &out, &detail), detail)
    return swiftRational(out)
}

/// Writes a dimension as text, for example `L T^-1`.
public func formatDimension(_ d: DimensionVector) throws -> String {
    var x = cDimension(d)
    var buffer = [CChar](repeating: 0, count: Int(RM_DIMENSIONAL_TEXT_SIZE))
    var length = 0
    var detail = Detail()
    try check(
        rm_dimensional_format_dimension(&x, &buffer, buffer.count, &length, &detail), detail)
    return String(decoding: buffer.prefix(length).map { UInt8(bitPattern: $0) }, as: UTF8.self)
}

/// Reads a dimension from its text.
public func parseDimension(_ input: String) throws -> DimensionVector {
    var out = rm_dimensional_dimension()
    var detail = Detail()
    let code = input.withCString {
        rm_dimensional_parse_dimension($0, input.utf8.count, &out, &detail)
    }
    try check(code, detail)
    return swiftDimension(out)
}

/// Finds a named number by its symbol.
public func find(_ symbol: String) throws -> NamedNumber {
    var out = rm_dimensional_number()
    var detail = Detail()
    let code = symbol.withCString {
        rm_dimensional_find($0, symbol.utf8.count, &out, &detail)
    }
    try check(code, detail)
    return swiftNumber(out)
}

/// Gives the named number at a position of the catalog.
public func catalog(_ index: Int) throws -> NamedNumber {
    var out = rm_dimensional_number()
    var detail = Detail()
    try check(rm_dimensional_catalog(index, &out, &detail), detail)
    return swiftNumber(out)
}

/// Gives the count of named numbers in the catalog.
public func catalogLen() -> Int {
    rm_dimensional_catalog_len()
}

/// Gives the kind of an error code.
public func errorKind(_ code: Int32) -> Int32 {
    rm_dimensional_error_kind(code)
}

/// Gives the name of the kind of an error code.
public func errorKindName(_ code: Int32) -> String {
    String(cString: rm_dimensional_error_kind_name(code))
}

/// Gives the version of the C library.
public func version() -> String {
    String(cString: rm_dimensional_version())
}
