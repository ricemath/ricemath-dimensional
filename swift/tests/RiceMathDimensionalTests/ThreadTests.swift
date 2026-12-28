import Foundation
import XCTest

@testable import RiceMathDimensional

final class ThreadTests: XCTestCase {
    /// Given four threads, when each calls the library many times, then each result is exact.
    func testFourThreads() async throws {
        let expected = try reynolds(rho: 998.2, v: 1.5, l: 0.05, mu: 0.001002)
        let results = try await withThrowingTaskGroup(of: Int.self) { group in
            for _ in 0..<4 {
                group.addTask {
                    var good = 0
                    for _ in 0..<2000 {
                        if try reynolds(rho: 998.2, v: 1.5, l: 0.05, mu: 0.001002) == expected {
                            good += 1
                        }
                        do {
                            _ = try reynolds(rho: -1, v: 1.5, l: 0.05, mu: 0.001002)
                        } catch let error as DimensionalError {
                            if error.field == "rho" { good += 1 }
                        }
                    }
                    return good
                }
            }
            return try await group.reduce(0, +)
        }
        XCTAssertEqual(results, 4 * 4000)
    }
}
