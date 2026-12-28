import Foundation
import XCTest

@testable import RiceMathDimensional

final class ReplayTests: XCTestCase {
    private func floats<T: BinaryFloatingPoint & Sendable>(
        _ file: String, _ table: [String: @Sendable ([T]) throws -> T], single: Bool
    ) throws -> (rows: Int, names: Set<String>) {
        var rows = 0
        var seen = Set<String>()
        for c in try dataRows(file) {
            let function = c[0]
            guard let call = table[function] else {
                XCTFail("\(file): no call for \(function)")
                continue
            }
            seen.insert(function)
            let args = c[1].split(separator: ",").map { T(number(String($0))) }
            rows += 1
            do {
                let y = Double(try call(args))
                if c[2] != "-" {
                    XCTFail("\(file) \(function)(\(c[1])): expected error \(c[2])")
                    continue
                }
                let oracle = Double(c[3])!
                let scale = Double(c[4])!
                let k = Double(c[5])!
                let eps = single ? Double(Float.ulpOfOne) : Double.ulpOfOne
                let tiny = single ? Double(Float.leastNormalMagnitude) : Double.leastNormalMagnitude
                XCTAssertLessThanOrEqual(
                    abs(y - oracle), k * (eps * scale + tiny),
                    "\(file) \(function)(\(c[1])): \(y) differs from \(oracle)")
            } catch let error as DimensionalError {
                XCTAssertEqual(errorText(error), c[2], "\(file) \(function)(\(c[1]))")
            }
        }
        return (rows, seen)
    }

    /// Given the replay data of the Java tests, when the Swift calls run, then each agrees.
    func testReplayOfDoubleAndFloatValues() throws {
        let d = try floats("values.tsv", doubleFunctions, single: false)
        let f = try floats("values_f32.tsv", floatFunctions, single: true)
        XCTAssertGreaterThan(d.rows, 300)
        XCTAssertGreaterThan(f.rows, 300)
        let all = Set(doubleFunctions.keys).union(floatFunctions.keys)
        for name in all.sorted() where !d.names.contains(name) || !f.names.contains(name) {
            print("REPLAY: \(name) has no row in the replay files for at least one precision, so it is not replayed")
        }
        print("REPLAY: \(d.rows) double rows and \(f.rows) float rows agree")
    }

    private func dims(_ p: [String], _ n: Int) -> [DimensionVector] {
        (0..<n).map { i in DimensionVector((0..<7).map { Int32(p[1 + 7 * i + $0])! }) }
    }

    private func csv(_ d: DimensionVector) -> String { d.exponents.map { String($0) }.joined(separator: ",") }

    private func fraction(_ r: Rational) -> String { r.den == 1 ? "\(r.num)" : "\(r.num)/\(r.den)" }

    private func run(_ function: String, _ text: String) throws -> String {
        let p = text.split(separator: ",", omittingEmptySubsequences: false).map(String.init)
        switch function {
        case "rank":
            return String(try rank(dims(p, Int(p[0])!)))
        case "product_dimension":
            let n = Int(p[0])!
            let e = p[(1 + 7 * n)...].map { Int64($0)! }
            return csv(try productDimension(dims(p, n), exponents: e))
        case "nullspace_basis":
            let rows = try nullspaceBasis(dims(p, Int(p[0])!))
            var parts: [String] = [String(rows.count)]
            for row in rows { parts.append(row.map { String($0) }.joined(separator: ",")) }
            return parts.joined(separator: ",")
        case "default_repeating":
            let r = try defaultRepeating(dims(p, Int(p[0])!))
            var parts: [String] = [String(r.count)]
            parts += r.map { String($0) }
            return parts.joined(separator: ",")
        case "pi_groups":
            let n = Int(p[0])!
            let count = Int(p[1 + 7 * n])!
            let repeating = (0..<count).map { Int(p[2 + 7 * n + $0])! }
            let g = try piGroups(dims(p, n), repeating: repeating)
            var parts: [String] = [String(g.count)]
            for row in g { parts += row.map { fraction($0) } }
            return parts.joined(separator: ",")
        case "format_dimension":
            return try formatDimension(DimensionVector(p.prefix(7).map { Int32($0)! } as [Int32]))
        case "parse_dimension":
            return csv(try parseDimension(text))
        case "find":
            return try find(text).function
        case "catalog":
            let n = try catalog(Int(text)!)
            let f = n.factors.map { "\($0.name):\($0.exponent):\(csv($0.dimension))" }
            let head: [String] = [n.symbol, n.name, n.function, n.definition]
            let tail: [String] = [String(n.denominator), f.joined(separator: ";")]
            return (head + tail).joined(separator: "|")
        default:
            throw invalid("function", "unknown function \(function)")
        }
    }

    /// Given the exact replay data, when the Swift calls run, then each text agrees.
    func testReplayOfExactResults() throws {
        var rows = 0
        var skipped = 0
        for c in try dataRows("exact.tsv") {
            if c[2] == "InvalidInput:out" || c[2] == "InvalidInput:buf" {
                skipped += 1  // The package sizes the output itself.
                continue
            }
            rows += 1
            do {
                let got = try run(c[0], c[1])
                XCTAssertEqual(c[2], "-", "exact.tsv \(c[0])(\(c[1])): expected error \(c[2])")
                XCTAssertEqual(got, c[3], "exact.tsv \(c[0])(\(c[1]))")
            } catch let error as DimensionalError {
                XCTAssertEqual(errorText(error), c[2], "exact.tsv \(c[0])(\(c[1]))")
            }
        }
        XCTAssertGreaterThan(rows, 300)
        print("REPLAY: \(rows) exact rows agree, \(skipped) buffer-size rows skipped (the package sizes the output)")
    }
}
