// This code is part of alqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

import Foundation

/// A value of JSON, to be read field by field and compared.
enum JSON: Decodable, Equatable, Sendable {
    case null
    case bool(Bool)
    case number(Double)
    case text(String)
    case list([JSON])
    case object([String: JSON])

    static func read(contentsOfFile path: String) throws -> JSON {
        try JSONDecoder().decode(JSON.self, from: try Data(contentsOf: URL(fileURLWithPath: path)))
    }

    init(from decoder: any Decoder) throws {
        let value = try decoder.singleValueContainer()
        if value.decodeNil() {
            self = .null
        } else if let bool = try? value.decode(Bool.self) {
            self = .bool(bool)
        } else if let number = try? value.decode(Double.self) {
            self = .number(number)
        } else if let text = try? value.decode(String.self) {
            self = .text(text)
        } else if let items = try? value.decode([JSON].self) {
            self = .list(items)
        } else {
            self = .object(try value.decode([String: JSON].self))
        }
    }

    static func numbers(_ numbers: [Double]) -> JSON {
        .list(numbers.map { .number($0) })
    }

    static func numbers(_ numbers: [Int]) -> JSON {
        .numbers(numbers.map(Double.init))
    }

    /// Pairs of a name and a number, in the order of the names.
    static func pairs(_ numbers: [String: Double]) -> JSON {
        .list(numbers.sorted(by: <).map { .list([.text($0.key), .number($0.value)]) })
    }

    static func pairs(_ numbers: [String: Int]) -> JSON {
        .pairs(numbers.mapValues(Double.init))
    }

    /// Says where another value differs, or gives `nil` if it does not. The last digits of a number may differ, as
    /// they do between processors.
    func findDifference(_ actual: JSON, at place: String = "") -> String? {
        switch (self, actual) {
        case (.object(let expected), .object(let actual)):
            guard expected.keys.sorted() == actual.keys.sorted() else {
                return "\(place) has \(actual.keys.sorted()), and not \(expected.keys.sorted())"
            }
            return expected.lazy.compactMap { $1.findDifference(actual[$0]!, at: "\(place).\($0)") }.first
        case (.list(let expected), .list(let actual)):
            guard expected.count == actual.count else {
                return "\(place) has \(actual.count) values, and not \(expected.count)"
            }
            return zip(expected, actual).enumerated().lazy
                .compactMap { $1.0.findDifference($1.1, at: "\(place)[\($0)]") }.first
        case (.number(let expected), .number(let actual)):
            return abs(expected - actual) <= 1e-9 ? nil : "\(place) is \(actual), and not \(expected)"
        default:
            return self == actual ? nil : "\(place) is \(actual), and not \(self)"
        }
    }
}

/// A field of an object, or an item of a list, that a test asks for: it fails if there is none, or of another type.
extension JSON {
    struct Missing: Error {
        let name: String
    }

    var fields: [String: JSON] {
        if case .object(let fields) = self { fields } else { [:] }
    }

    var items: [JSON] {
        if case .list(let items) = self { items } else { [] }
    }

    var number: Double? {
        if case .number(let number) = self { number } else { nil }
    }

    var integer: Int? {
        number.map { Int($0) }
    }

    var text: String? {
        if case .text(let text) = self { text } else { nil }
    }

    var isTrue: Bool {
        self == .bool(true)
    }

    subscript(_ name: String) -> JSON? {
        fields[name]
    }

    func getText(_ name: String) throws -> String {
        guard let text = self[name]?.text else {
            throw Missing(name: name)
        }
        return text
    }

    func getInteger(_ name: String) throws -> Int {
        guard let integer = self[name]?.integer else {
            throw Missing(name: name)
        }
        return integer
    }

    /// The whole numbers of a list, or none if there is no such field.
    func getIntegers(_ name: String) -> [Int] {
        self[name]?.items.compactMap(\.integer) ?? []
    }

    /// The numbers of a list, or none if there is no such field.
    func getNumbers(_ name: String) -> [Double] {
        self[name]?.items.compactMap(\.number) ?? []
    }

    func getTexts(_ name: String) -> [String] {
        self[name]?.items.compactMap(\.text) ?? []
    }
}
