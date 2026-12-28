import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// Given the C headers, when the test reads them, then each function has a call or a reason.
    func testEachHeaderFunctionHasACallOrAReason() throws {
        let pattern = try NSRegularExpression(pattern: #"\b(rm_dimensional_\w+)\("#)
        var names = Set<String>()
        for header in ["ricemath_dimensional.h", "ricemath_dimensional_uncertain.h"] {
            let url = repositoryRoot.appendingPathComponent("capi/include/\(header)")
            let text = try readText(url)
            let range = NSRange(text.startIndex..., in: text)
            for match in pattern.matches(in: text, range: range) {
                names.insert((text as NSString).substring(with: match.range(at: 1)))
            }
        }
        XCTAssertFalse(names.isEmpty, "the test found no function name in the headers")
        let sources = repositoryRoot.appendingPathComponent("swift/Sources/RiceMathDimensional")
        var wrapper = ""
        for file in try FileManager.default.contentsOfDirectory(atPath: sources.path)
        where file.hasSuffix(".swift") {
            wrapper += try readText(sources.appendingPathComponent(file))
        }
        let reasons = try readText(repositoryRoot.appendingPathComponent("swift/not-in-this-package.tsv"))
        let listed = Set(reasons.split(separator: "\n").map { String($0.split(separator: "\t")[0]) })
        let missing = names.filter { !wrapper.contains("\($0)(") && !listed.contains($0) }.sorted()
        XCTAssertTrue(missing.isEmpty, "no call and no reason for: \(missing.joined(separator: ", "))")
        for line in reasons.split(separator: "\n") {
            let parts = line.split(separator: "\t")
            XCTAssertEqual(parts.count, 2, "a line of the reason file needs a function and a reason")
            XCTAssertTrue(names.contains(String(parts[0])), "\(parts[0]) is not in the headers")
        }
    }
}
