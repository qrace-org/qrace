# This code is part of alqontrol.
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
# Generated from the abi.json of alqontrol by rfqontrol-bindgen. Do not edit.

require_relative 'enums'
require_relative 'runtime'

module AlqontrolLayer
  # What a server says of a quantum computer.
  BackendInfo = Struct.new(
    # Zero-terminated text the backend owns, valid until it is freed, as are the two below.
    :name,
    :version,
    # What its owners say of it, or empty text.
    :description,
    :num_qubits,
    :is_online,
    :is_simulator,
    keyword_init: true
  )

  # Makes BackendInfo of the bytes C has for it.
  def self.read_backend_info(bytes)
    name_, version, description, num_qubits, is_online, is_simulator = bytes.unpack('JJJJCCx6')
    BackendInfo.new(
      name: read_text(name_),
      version: read_text(version),
      description: read_text(description),
      num_qubits: num_qubits,
      is_online: (is_online != 0),
      is_simulator: (is_simulator != 0),
    )
  end

  # A complex number: a real and an imaginary part.
  Complex = Struct.new(
    :re,
    :im,
    keyword_init: true
  )

  # What C has for Complex, as bytes.
  def self.pack_complex(item, arena)
    item ||= Complex.new
    raise TypeError, "expected Complex, not #{item.class}" unless item.is_a?(Complex)

    [
      check_number((item.re || 0), 're'),
      check_number((item.im || 0), 'im'),
    ].pack('dd')
  end

  # Makes Complex of the bytes C has for it.
  def self.read_complex(bytes)
    re, im = bytes.unpack('dd')
    Complex.new(
      re: re,
      im: im,
    )
  end

  # One key and its count: a value of the bits and how many shots measured it, or the name of
  # an operation and how many of it a circuit has.
  Count = Struct.new(
    # A value of the bits is written as Qiskit writes it: a character a bit, the first bit of
    # a register last, and the registers apart by a space, the first register last.
    # Zero-terminated text the counts own, valid until the counts are freed.
    :key,
    :count,
    keyword_init: true
  )

  # Makes Count of the bytes C has for it.
  def self.read_count(bytes)
    key, count = bytes.unpack('JQ')
    Count.new(
      key: read_text(key),
      count: count,
    )
  end

  # Two qubits of a device that a gate can be on, whichever is the first.
  Coupling = Struct.new(
    :qubit1,
    :qubit2,
    keyword_init: true
  )

  # What C has for Coupling, as bytes.
  def self.pack_coupling(item, arena)
    item ||= Coupling.new
    raise TypeError, "expected Coupling, not #{item.class}" unless item.is_a?(Coupling)

    [
      check_range((item.qubit1 || 0), 0, 0xFFFF_FFFF_FFFF_FFFF, 'qubit1'),
      check_range((item.qubit2 || 0), 0, 0xFFFF_FFFF_FFFF_FFFF, 'qubit2'),
    ].pack('JJ')
  end

  # Makes Coupling of the bytes C has for it.
  def self.read_coupling(bytes)
    qubit1, qubit2 = bytes.unpack('JJ')
    Coupling.new(
      qubit1: qubit1,
      qubit2: qubit2,
    )
  end

  # One Pauli string of an observable, and the number it is multiplied by.
  PauliTerm = Struct.new(
    # Zero-terminated text the observable owns, valid until the observable is freed.
    :label,
    :coefficient,
    keyword_init: true
  )

  # Makes PauliTerm of the bytes C has for it.
  def self.read_pauli_term(bytes)
    label, coefficient = bytes.unpack('Jd')
    PauliTerm.new(
      label: read_text(label),
      coefficient: coefficient,
    )
  end

  # Qubits or bits declared under one name.
  Register = Struct.new(
    # Zero-terminated text the circuit owns, valid until the circuit is freed.
    :name,
    :size,
    # Whether it is declared with a size, as `qubit[2] q;`, so that its members are `q[0]` and
    # `q[1]`. One declared without, as `qubit q;`, is `q`.
    :is_indexed,
    keyword_init: true
  )

  # Makes Register of the bytes C has for it.
  def self.read_register(bytes)
    name_, size, is_indexed = bytes.unpack('JJCx7')
    Register.new(
      name: read_text(name_),
      size: size,
      is_indexed: (is_indexed != 0),
    )
  end
end
