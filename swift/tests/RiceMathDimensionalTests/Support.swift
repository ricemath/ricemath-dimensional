import Foundation
import XCTest

@testable import RiceMathDimensional

/// The root of the repository, found from the place of this file.
let repositoryRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// The folder of the replay data of the repository.
var fixturesFolder: URL {
    if let path = ProcessInfo.processInfo.environment["RICEMATH_FIXTURES"] {
        return URL(fileURLWithPath: path)
    }
    return repositoryRoot.appendingPathComponent("tests/fixtures")
}

/// Reads a text file of the repository. A missing file is a failure.
func readText(_ url: URL) throws -> String {
    try String(contentsOf: url, encoding: .utf8)
}

func need<T>(_ values: [T], _ count: Int) throws {
    guard values.count == count else { throw invalid("args", "needs \(count) values") }
}

/// Reads the data lines of a replay file, without comments and the header.
func dataRows(_ name: String) throws -> [[String]] {
    try readText(fixturesFolder.appendingPathComponent(name))
        .split(separator: "\n", omittingEmptySubsequences: true)
        .filter { !$0.hasPrefix("#") && !$0.hasPrefix("function\t") }
        .map { $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init) }
}

func number(_ text: String) -> Double {
    switch text.lowercased() {
    case "nan": return .nan
    case "inf", "+inf", "infinity": return .infinity
    case "-inf", "-infinity": return -.infinity
    default: return Double(text) ?? .nan
    }
}

/// Writes the error of a replay row in the form of the replay files.
func errorText(_ error: DimensionalError) -> String {
    error.kind == .noValue ? "NoValue" : "InvalidInput:\(error.field)"
}
