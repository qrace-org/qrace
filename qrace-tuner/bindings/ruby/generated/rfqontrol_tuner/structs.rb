# This code is part of rfqontrol-tuner.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
#
# Generated from the abi.json of rfqontrol_tuner by rfqontrol-bindgen. Do not edit.

require_relative 'enums'
require_relative 'runtime'

module RfqontrolTunerLayer
  # What a sweep steps through. Its pointers are valid until what holds the dataset is freed.
  Axis = Struct.new(
    :name,
    :values,
    # Its attributes, a JSON object.
    :attributes,
    keyword_init: true
  )

  # Makes Axis of the bytes C has for it.
  def self.read_axis(bytes)
    name_, values, length, attributes = bytes.unpack('JJJJ')
    Axis.new(
      name: read_text(name_),
      values: read_numbers(values, length, 8, 'd'),
      attributes: read_text(attributes),
    )
  end

  # A node of a tune starting, for its elements, or ending. Its pointers are valid until the tune's next event is
  # asked for.
  Event = Struct.new(
    :kind,
    :node,
    # The qubits or couplers the node runs for, or ran for.
    :elements,
    keyword_init: true
  )

  # Makes Event of the bytes C has for it.
  def self.read_event(bytes)
    kind, node, elements, element_count = bytes.unpack('lx4JJJ')
    Event.new(
      kind: get_choice(EVENT_KIND, kind),
      node: read_text(node),
      elements: read_numbers(elements, element_count, 8, 'J').map { |value| read_text(value) },
    )
  end

  # A value an analysis found, with its standard error if the fit gives one. `name` is valid until what holds
  # it is freed.
  Fit = Struct.new(
    :name,
    :value,
    # The standard error, if `has_error`.
    :error,
    :has_error,
    keyword_init: true
  )

  # Makes Fit of the bytes C has for it.
  def self.read_fit(bytes)
    name_, value_, error, has_error = bytes.unpack('JddCx7')
    Fit.new(
      name: read_text(name_),
      value: value_,
      error: error,
      has_error: (has_error != 0),
    )
  end

  # One element of a run: `RFQ_TUNER_OK` with a null `message`, or the status and the message of why it is not
  # calibrated. Its pointers are valid until the run is freed.
  Outcome = Struct.new(
    :element,
    :status,
    :message,
    keyword_init: true
  )

  # Makes Outcome of the bytes C has for it.
  def self.read_outcome(bytes)
    element, status, message = bytes.unpack('Jlx4J')
    Outcome.new(
      element: read_text(element),
      status: get_choice(STATUS, status),
      message: read_text(message),
    )
  end

  # What was measured over the axes it names, in C order, the last axis varying fastest: `length` is the
  # product of their lengths. `imaginary` is null for a real variable. Its pointers are valid until what
  # holds the dataset is freed.
  Variable = Struct.new(
    :name,
    :axes,
    :real,
    :imaginary,
    # Its attributes, a JSON object.
    :attributes,
    keyword_init: true
  )

  # Makes Variable of the bytes C has for it.
  def self.read_variable(bytes)
    name_, axes, axis_count, real, imaginary, length, attributes = bytes.unpack('JJJJJJJ')
    Variable.new(
      name: read_text(name_),
      axes: read_numbers(axes, axis_count, 8, 'J').map { |value| read_text(value) },
      real: read_numbers(real, length, 8, 'd'),
      imaginary: read_numbers(imaginary, length, 8, 'd'),
      attributes: read_text(attributes),
    )
  end
end
