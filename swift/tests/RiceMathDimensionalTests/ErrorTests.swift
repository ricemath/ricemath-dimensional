import XCTest

@testable import RiceMathDimensional

final class ErrorTests: XCTestCase {
    /// Given a negative density, when reynolds runs, then it throws invalidInput at rho.
    func testInvalidInputNamesTheField() {
        XCTAssertThrowsError(try reynolds(rho: -1.0, v: 1.5, l: 0.05, mu: 0.001002)) { error in
            let e = error as? DimensionalError
            XCTAssertEqual(e?.kind, .invalidInput)
            XCTAssertEqual(e?.field, "rho")
            XCTAssertEqual(e?.position, 0)
            XCTAssertFalse(e?.reason.isEmpty ?? true)
        }
    }

    /// Given a bad standard deviation, when a measured call runs, then it throws badStdDev.
    func testBadStdDev() {
        let bad = Measured(1.0, stdDev: -1)
        XCTAssertThrowsError(try mach(v: bad, c: Measured(340))) { error in
            XCTAssertEqual((error as? DimensionalError)?.kind, .badStdDev)
        }
    }

    /// Given a list of the wrong length, when a propagate call runs, then it throws.
    func testPropagateLength() {
        XCTAssertThrowsError(try machPropagate(values: [1.0], stdDevs: [0.0, 0.0])) { error in
            XCTAssertEqual((error as? DimensionalError)?.kind, .invalidInput)
        }
    }

    /// Given a result with a standard deviation, when it is read, then note and gradient show.
    func testMeasuredResultAndPropagation() throws {
        let r = try mach(v: Measured(100, stdDev: 1), c: Measured(340))
        XCTAssertEqual(r.value, 100.0 / 340.0)
        XCTAssertGreaterThan(r.stdDev, 0)
        XCTAssertEqual(r.note.kind, .none)
        let p = try machPropagate(values: [100, 340], stdDevs: [1, 0])
        XCTAssertEqual(p.value, r.value)
        XCTAssertEqual(p.stdDev, r.stdDev, accuracy: 1e-15)
        XCTAssertEqual(p.gradient.count, 2)
        let single = try mach(v: MeasuredFloat(100, stdDev: 1), c: MeasuredFloat(340))
        XCTAssertEqual(single.value, Float(100.0) / Float(340.0))
    }

    /// Given a bad catalog index and bad text, when the calls run, then each throws.
    func testStructureErrors() {
        XCTAssertThrowsError(try catalog(catalogLen()))
        XCTAssertThrowsError(try find("no such symbol"))
        XCTAssertThrowsError(try rationalNew(num: 1, den: 0))
        XCTAssertThrowsError(try parseDimension("not a dimension (("))
        XCTAssertFalse(version().isEmpty)
        XCTAssertEqual(errorKindName(1), "invalid_input")
        XCTAssertEqual(Note(code: 1 + 256).input, 0)
    }
}
