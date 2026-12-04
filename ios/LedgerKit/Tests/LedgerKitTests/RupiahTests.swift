import XCTest
@testable import LedgerKit

final class RupiahTests: XCTestCase {
    func testThousands() { XCTAssertEqual(Rupiah.format(25000), "Rp 25.000") }
    func testMillions() { XCTAssertEqual(Rupiah.format(1_500_000), "Rp 1.500.000") }
    func testNegative() { XCTAssertEqual(Rupiah.format(-7500), "-Rp 7.500") }
    func testZero() { XCTAssertEqual(Rupiah.format(0), "Rp 0") }
}
