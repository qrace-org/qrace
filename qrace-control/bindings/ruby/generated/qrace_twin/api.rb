# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
#
# Generated from the abi.json of qrace_twin by qrace-control-bindgen. Do not edit.

require_relative 'enums'
require_relative 'handles'
require_relative 'native'
require_relative 'runtime'
require_relative 'structs'

module QraceTwinLayer
  # The version of the library this was generated from.
  VERSION = '2027.1.0-rc.6'

  # Raises the error of a call, if it failed.
  def self.check(status)
    return if status.zero?

    raise Qrace::Control::Error.new(
      get_choice(STATUS, status),
      read_text(Native::LAST_ERROR_MESSAGE.call.to_i),
      0,
      0,
      nil
    )
  end

  # Reads a text the library gave away, and frees it.
  def self.take_text(address)
    read_text(address)
  ensure
    Native::FREE_STRING.call(address)
  end

  # Writes the values of a chip to `*values`, every one of them set that it has. Its pointers are
  # valid until the chip is freed.
  def self.chip_get_values(chip)
    call([check_handle(chip, Chip)]) do |arena|
      chip_native = (chip&.address || 0)
      values_native = arena.allocate(72)
      check(Native::CHIP_GET_VALUES.call(chip_native, values_native))
      read_chip_values(read_bytes(values_native, 72))
    end
  end

  # Makes a chip of values, and checks it as `qrace_twin_chip_read` checks one it reads. A name given
  # twice is refused. The values are copied: they may be freed once it returns.
  #
  # On success `*chip` is a handle to free with `qrace_twin_chip_free`; on failure it is null.
  def self.chip_new(values)
    call([]) do |arena|
      values_native = arena.copy_structs([values].compact) { |value| pack_chip_values(value, arena) }
      chip_native = arena.allocate(8)
      check(Native::CHIP_NEW.call(values_native, chip_native))
      Chip.new(read_numbers(chip_native, 1, 8, 'J').first)
    end
  end

  # Reads a chip from text of a format, and checks it: that it has the attributes of a chip and no
  # others, each of its type and in its range, and that its names match.
  #
  # On success `*chip` is a handle to free with `qrace_twin_chip_free`; on failure it is null.
  def self.chip_read(text, format)
    call([]) do |arena|
      text_native = arena.copy_text(text)
      format_native = get_number(QRACE_CONTROL_FORMAT, format, 'format')
      chip_native = arena.allocate(8)
      check(Native::CHIP_READ.call(text_native, format_native, chip_native))
      Chip.new(read_numbers(chip_native, 1, 8, 'J').first)
    end
  end

  # Writes a chip to `*json`, every attribute of it set. Free it with `qrace_twin_free_string`.
  def self.chip_to_json(chip)
    call([check_handle(chip, Chip)]) do |arena|
      chip_native = (chip&.address || 0)
      json_native = arena.allocate(8)
      check(Native::CHIP_TO_JSON.call(chip_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Writes the twin's addresses to `*addresses`. Its pointers are valid until the twin is stopped.
  def self.get_addresses(twin)
    call([check_handle(twin, QraceControlTwin)]) do |arena|
      twin_native = (twin&.address || 0)
      addresses_native = arena.allocate(40)
      check(Native::GET_ADDRESSES.call(twin_native, addresses_native))
      read_addresses(read_bytes(addresses_native, 40))
    end
  end

  # Writes the version of the library that is loaded to `*version`, as `2027.1.0-rc.6`. It may be
  # another than the one a program was compiled with. Free it with `qrace_twin_free_string`.
  def self.get_version
    call([]) do |arena|
      version_native = arena.allocate(8)
      check(Native::GET_VERSION.call(version_native))
      take_text(read_numbers(version_native, 1, 8, 'J').first)
    end
  end

  # Starts the digital twin of a chip, its wiring and its instruments, on free local ports, and
  # writes its handle to `*twin`, or null if it fails. The chip and the wiring are copied: they may
  # be freed once it returns.
  #
  # `options` is null for the defaults. A chip and a wiring that do not fit each other, or a module
  # that does not fit the wiring, are `QRACE_TWIN_INVALID_INPUT`.
  def self.start(chip, wiring, options)
    call([check_handle(chip, Chip), check_handle(wiring, Wiring)]) do |arena|
      chip_native = (chip&.address || 0)
      wiring_native = (wiring&.address || 0)
      options_native = arena.copy_structs([options].compact) { |value| pack_options(value, arena) }
      twin_native = arena.allocate(8)
      check(Native::START.call(chip_native, wiring_native, options_native, twin_native))
      QraceControlTwin.new(read_numbers(twin_native, 1, 8, 'J').first)
    end
  end

  # Writes the values of a wiring to `*values`. Its pointers are valid until the wiring is freed.
  def self.wiring_get_values(wiring)
    call([check_handle(wiring, Wiring)]) do |arena|
      wiring_native = (wiring&.address || 0)
      values_native = arena.allocate(96)
      check(Native::WIRING_GET_VALUES.call(wiring_native, values_native))
      read_wiring_values(read_bytes(values_native, 96))
    end
  end

  # Makes a wiring of values, and checks it as `qrace_twin_wiring_read` checks one it reads, as
  # `qrace_twin_chip_new` makes a chip. Free it with `qrace_twin_wiring_free`.
  def self.wiring_new(values)
    call([]) do |arena|
      values_native = arena.copy_structs([values].compact) { |value| pack_wiring_values(value, arena) }
      wiring_native = arena.allocate(8)
      check(Native::WIRING_NEW.call(values_native, wiring_native))
      Wiring.new(read_numbers(wiring_native, 1, 8, 'J').first)
    end
  end

  # Reads a wiring from text of a format, as `qrace_twin_chip_read` reads a chip. Its values are
  # checked as far as they can be without the chip and the cluster, which starting a twin checks.
  # Free it with `qrace_twin_wiring_free`.
  def self.wiring_read(text, format)
    call([]) do |arena|
      text_native = arena.copy_text(text)
      format_native = get_number(QRACE_CONTROL_FORMAT, format, 'format')
      wiring_native = arena.allocate(8)
      check(Native::WIRING_READ.call(text_native, format_native, wiring_native))
      Wiring.new(read_numbers(wiring_native, 1, 8, 'J').first)
    end
  end

  # Writes a wiring to `*json`. Free it with `qrace_twin_free_string`.
  def self.wiring_to_json(wiring)
    call([check_handle(wiring, Wiring)]) do |arena|
      wiring_native = (wiring&.address || 0)
      json_native = arena.allocate(8)
      check(Native::WIRING_TO_JSON.call(wiring_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end
end
