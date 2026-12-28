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

#include <cstddef>
#include <cstdint>
#include <initializer_list>
#include <limits>
#include <stdexcept>
#include <string>
#include <type_traits>
#include <vector>

namespace alqontrol {

namespace detail {

/// Whether a type is one of `Others`.
template <typename T, typename... Others>
inline constexpr bool is_any_of = (std::is_same_v<T, Others> || ...);

/// Whether a type is one of characters. C++ has had `char8_t` since C++20.
template <typename T>
inline constexpr bool is_character = is_any_of<T, char, wchar_t, char16_t, char32_t>;
#ifdef __cpp_char8_t
template <>
inline constexpr bool is_character<char8_t> = true;
#endif

/// Whether a type is one of whole numbers. C++ counts `bool` and the characters as such, and `'1'` is 49.
template <typename T>
inline constexpr bool is_whole = std::is_integral_v<T> && !std::is_same_v<T, bool> && !is_character<T>;

}  // namespace detail

/// A whole number: a qubit, a bit, or how many there are. It is made of an `int`, a `std::size_t` or
/// another type of whole numbers, and not of a `double` or a `char`: `rz(0, 0.5)`, whose arguments are the
/// wrong way round, does not compile.
class WholeNumber {
public:
    /// Takes a number of any such type.
    template <typename T, typename = std::enable_if_t<detail::is_whole<T>>>
    WholeNumber(T number) : bits_(static_cast<std::uint64_t>(number)) {
        if constexpr (std::is_signed_v<T>) {
            is_negative_ = number < 0;
        }
    }

    /// Gives the number, or throws a `std::invalid_argument` that calls it by `name` if it is below 0.
    std::uint64_t get_unsigned(const std::string& name) const {
        if (is_negative_) {
            const std::string number = std::to_string(static_cast<std::int64_t>(bits_));
            throw std::invalid_argument(name + " is " + number + ", and is to be 0 or more");
        }
        return bits_;
    }

    /// Gives the number, or throws a `std::invalid_argument` that calls it by `name` if it has no place in
    /// 32 bits.
    std::int32_t get_int32(const std::string& name) const {
        const auto number = static_cast<std::int64_t>(bits_);
        const bool is_wrapped = !is_negative_ && number < 0;
        if (is_wrapped || number < std::numeric_limits<std::int32_t>::min()
            || number > std::numeric_limits<std::int32_t>::max()) {
            throw std::invalid_argument(name + " does not fit in 32 bits");
        }
        return static_cast<std::int32_t>(number);
    }

private:
    /// The number, and one below 0 as its two's complement.
    std::uint64_t bits_;
    bool is_negative_ = false;
};

/// Qubits, or bits: one, `0`, a list of them, `{0, 1}`, or any container of whole numbers, such as a
/// `std::vector<int>`.
class WholeNumbers {
public:
    /// Takes a list of numbers.
    WholeNumbers(std::initializer_list<WholeNumber> numbers) : numbers_(numbers) {}

    /// Takes one number.
    template <typename T, typename = std::enable_if_t<detail::is_whole<T>>>
    WholeNumbers(T number) : numbers_{WholeNumber(number)} {}

    /// Takes the numbers of a container.
    template <
        typename Container,
        typename Number = typename Container::value_type,
        typename = std::enable_if_t<detail::is_whole<Number>>>
    WholeNumbers(const Container& numbers) : numbers_(numbers.begin(), numbers.end()) {}

    /// Gives the numbers, or throws a `std::invalid_argument` that calls one of them by `name` if it is
    /// below 0.
    std::vector<std::size_t> get_unsigned(const std::string& name) const {
        std::vector<std::size_t> numbers;
        numbers.reserve(numbers_.size());
        for (const WholeNumber& number : numbers_) {
            numbers.push_back(number.get_unsigned(name));
        }
        return numbers;
    }

private:
    std::vector<WholeNumber> numbers_;
};

namespace detail {

/// The numbers of the library as `int`, which holds any qubit there is.
inline std::vector<int> to_ints(const std::vector<std::size_t>& numbers) {
    return std::vector<int>(numbers.begin(), numbers.end());
}

}  // namespace detail

}  // namespace alqontrol
