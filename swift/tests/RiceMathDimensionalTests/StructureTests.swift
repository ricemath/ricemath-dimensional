import XCTest

@testable import RiceMathDimensional

final class StructureTests: XCTestCase {
    private let length = DimensionVector([0, 1, 0, 0, 0, 0, 0])
    private let time = DimensionVector([0, 0, 1, 0, 0, 0, 0])

    /// Given two dimensions, when they are combined, then the exponents add and subtract.
    func testDimensionAlgebra() throws {
        let speed = try dimensionQuotient(length, time)
        XCTAssertEqual(speed.exponents, [0, 1, -1, 0, 0, 0, 0])
        XCTAssertEqual(try dimensionProduct(speed, time), length)
        XCTAssertEqual(try dimensionPower(length, 2).exponents[1], 2)
        XCTAssertEqual(try rank([length, time, speed]), 2)
        let echelon = try echelonForm([length, time, speed])
        XCTAssertEqual(echelon.rank, 2)
        XCTAssertEqual(echelon.variables, 3)
    }

    /// Given fractions, when they are added and divided, then the result is exact.
    func testRationals() throws {
        let half = try rationalNew(num: 1, den: 2)
        let third = try rationalNew(num: 1, den: 3)
        XCTAssertEqual(try rationalCheckedAdd(half, third), Rational(num: 5, den: 6))
        XCTAssertEqual(try rationalCheckedSub(half, third), Rational(num: 1, den: 6))
        XCTAssertEqual(try rationalCheckedMul(half, third), Rational(num: 1, den: 6))
        XCTAssertEqual(try rationalCheckedDiv(half, third), Rational(num: 3, den: 2))
        XCTAssertEqual(try rationalCheckedNeg(half), Rational(num: -1, den: 2))
        XCTAssertThrowsError(try rationalCheckedDiv(half, Rational(num: 0, den: 1)))
    }

    /// Given the catalog, when it is read, then each named number can be found by its symbol.
    func testCatalog() throws {
        XCTAssertGreaterThan(catalogLen(), 0)
        let first = try catalog(0)
        XCTAssertEqual(try find(first.symbol), first)
        XCTAssertEqual(try formatDimension(try parseDimension("L")), "L")
    }
}
