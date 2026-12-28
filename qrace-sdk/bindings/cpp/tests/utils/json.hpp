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

#pragma once

#include <cctype>
#include <cmath>
#include <cstddef>
#include <initializer_list>
#include <map>
#include <sstream>
#include <stdexcept>
#include <string>
#include <type_traits>
#include <utility>
#include <variant>
#include <vector>

/// A value of JSON, which C++ has no reader of. It reads what `bindings/cases` has in it, and no more.
class Json {
public:
    using List = std::vector<Json>;
    using Object = std::map<std::string, Json>;

    Json() = default;
    Json(const char* text) : value_(std::string(text)) {}
    Json(std::string text) : value_(std::move(text)) {}
    Json(List items) : value_(std::move(items)) {}
    Json(Object fields) : value_(std::move(fields)) {}

    template <typename T, typename = std::enable_if_t<std::is_arithmetic_v<T>>>
    Json(T number) {
        if constexpr (std::is_same_v<T, bool>) {
            value_ = number;
        } else {
            value_ = static_cast<double>(number);
        }
    }

    template <typename T>
    Json(const std::vector<T>& items) : value_(List(items.begin(), items.end())) {}

    bool is_true() const {
        return std::get<bool>(value_);
    }

    double number() const {
        return std::get<double>(value_);
    }

    int integer() const {
        return static_cast<int>(number());
    }

    const std::string& text() const {
        return std::get<std::string>(value_);
    }

    const List& items() const {
        return std::get<List>(value_);
    }

    const Object& fields() const {
        return std::get<Object>(value_);
    }

    /// Gives a field of an object, or null if there is none of the name.
    const Json* find(const std::string& name) const {
        const auto field = fields().find(name);
        return field == fields().end() ? nullptr : &field->second;
    }

    /// Gives the numbers of a list, or none if there is no such field.
    template <typename T>
    std::vector<T> numbers(const std::string& name) const {
        std::vector<T> numbers;
        if (const Json* field = find(name)) {
            for (const Json& item : field->items()) {
                numbers.push_back(static_cast<T>(item.number()));
            }
        }
        return numbers;
    }

    /// Gives a number, or 0 if there is no such field.
    double number_or_0(const std::string& name) const {
        const Json* field = find(name);
        return field == nullptr ? 0 : field->number();
    }

    int integer_or_0(const std::string& name) const {
        return static_cast<int>(number_or_0(name));
    }

    /// Gives a text, or an empty one if there is no such field.
    std::string text_or_empty(const std::string& name) const {
        const Json* field = find(name);
        return field == nullptr ? "" : field->text();
    }

    bool is_set(const std::string& name) const {
        const Json* field = find(name);
        return field != nullptr && field->is_true();
    }

    /// Checks that another value is the same, but for the last digits of its numbers, which differ between
    /// processors. What `place` calls it is in the message if it is not.
    void require_same(const Json& actual, const std::string& place) const {
        if (value_.index() != actual.value_.index()) {
            throw std::logic_error(place + " is of another type");
        }
        if (const auto* expected_fields = std::get_if<Object>(&value_)) {
            require_same_names(*expected_fields, actual.fields(), place);
            for (const auto& [name, field] : *expected_fields) {
                field.require_same(actual.fields().at(name), place + ", " + name);
            }
        } else if (const auto* expected_items = std::get_if<List>(&value_)) {
            if (expected_items->size() != actual.items().size()) {
                throw std::logic_error(place + " has another length");
            }
            for (std::size_t index = 0; index < expected_items->size(); index++) {
                expected_items->at(index).require_same(actual.items()[index], place + ", " + std::to_string(index));
            }
        } else if (const auto* expected_number = std::get_if<double>(&value_)) {
            if (!(std::abs(*expected_number - actual.number()) <= tolerance)) {
                std::ostringstream message;
                message << place << " is " << actual.number() << ", and not " << *expected_number;
                throw std::logic_error(message.str());
            }
        } else if (const auto* expected_text = std::get_if<std::string>(&value_)) {
            if (*expected_text != actual.text()) {
                throw std::logic_error(place + " is " + actual.text() + "\nand not " + *expected_text);
            }
        } else if (value_ != actual.value_) {
            throw std::logic_error(place + " differs");
        }
    }

    friend bool operator==(const Json& left, const Json& right) {
        return left.value_ == right.value_;
    }

private:
    static constexpr double tolerance = 1e-9;

    static void require_same_names(const Object& expected, const Object& actual, const std::string& place) {
        for (const auto& field : expected) {
            if (actual.count(field.first) == 0) {
                throw std::logic_error(place + " has no " + field.first);
            }
        }
        for (const auto& field : actual) {
            if (expected.count(field.first) == 0) {
                throw std::logic_error(place + " has a " + field.first + " too");
            }
        }
    }

    std::variant<std::monostate, bool, double, std::string, List, Object> value_;
};

/// Reads the text of a JSON file.
class JsonReader {
public:
    static Json read(const std::string& text) {
        JsonReader reader(text);
        Json value = reader.read_value();
        reader.skip_spaces();
        reader.check(reader.place_ == text.size());
        return value;
    }

private:
    explicit JsonReader(const std::string& text) : text_(text) {}

    Json read_value() {
        skip_spaces();
        switch (peek()) {
        case '{': return read_object();
        case '[': return read_list();
        case '"': return read_text();
        case 't': return read_word("true", Json(true));
        case 'f': return read_word("false", Json(false));
        case 'n': return read_word("null", Json());
        default: return read_number();
        }
    }

    Json read_object() {
        Json::Object fields;
        read_members('}', [&] {
            const std::string name = read_text();
            skip_spaces();
            take(':');
            check(fields.emplace(name, read_value()).second);
        });
        return fields;
    }

    Json read_list() {
        Json::List items;
        read_members(']', [&] { items.push_back(read_value()); });
        return items;
    }

    /// Reads what is between two brackets, with a comma between one member and the next.
    template <typename ReadMember>
    void read_members(char end, const ReadMember& read_member) {
        place_++;
        skip_spaces();
        while (peek() != end) {
            read_member();
            skip_spaces();
            if (peek() != end) {
                take(',');
                skip_spaces();
            }
        }
        take(end);
    }

    std::string read_text() {
        std::string text;
        take('"');
        while (peek() != '"') {
            const char letter = text_[place_++];
            text += letter == '\\' ? read_escape() : letter;
        }
        take('"');
        return text;
    }

    char read_escape() {
        const char letter = peek();
        place_++;
        switch (letter) {
        case 'n': return '\n';
        case 't': return '\t';
        case '"':
        case '\\':
        case '/': return letter;
        default: throw std::logic_error("the tests read no \\" + std::string(1, letter) + " in JSON");
        }
    }

    Json read_number() {
        std::size_t length = 0;
        const double number = std::stod(text_.substr(place_, longest_number), &length);
        place_ += length;
        return number;
    }

    Json read_word(const std::string& word, const Json& value) {
        check(text_.compare(place_, word.size(), word) == 0);
        place_ += word.size();
        return value;
    }

    void skip_spaces() {
        while (place_ < text_.size() && std::isspace(static_cast<unsigned char>(text_[place_])) != 0) {
            place_++;
        }
    }

    char peek() const {
        check(place_ < text_.size());
        return text_[place_];
    }

    void take(char letter) {
        check(peek() == letter);
        place_++;
    }

    void check(bool is_right) const {
        if (!is_right) {
            throw std::logic_error("this is no JSON at " + std::to_string(place_));
        }
    }

    static constexpr std::size_t longest_number = 40;

    const std::string& text_;
    std::size_t place_ = 0;
};
