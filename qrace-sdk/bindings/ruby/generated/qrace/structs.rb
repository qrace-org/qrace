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
# Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

require_relative 'enums'
require_relative 'runtime'

module QraceLayer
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

  # A time in which a quantum computer runs the jobs of one user.
  Booking = Struct.new(
    # Zero-terminated text the bookings own, valid until they are freed, as is the one below.
    :id,
    # Whose it is, or empty text: only they and administrators are told.
    :user_id,
    # In seconds since 1970, in UTC, as is the one below.
    :starts_at,
    :ends_at,
    keyword_init: true
  )

  # Makes Booking of the bytes C has for it.
  def self.read_booking(bytes)
    id, user_id, starts_at, ends_at = bytes.unpack('JJdd')
    Booking.new(
      id: read_text(id),
      user_id: read_text(user_id),
      starts_at: starts_at,
      ends_at: ends_at,
    )
  end

  # What a quantum computer allows in a booking.
  BookingRules = Struct.new(
    # In seconds, as is the one below.
    :min_length,
    :max_length,
    # The bookings of one user that may start on a day, in UTC.
    :max_per_day,
    # How many seconds the user may run nothing before jobs of others are run meanwhile.
    :max_idle_time,
    # How far ahead a booking may start, in days.
    :max_days_ahead,
    keyword_init: true
  )

  # Makes BookingRules of the bytes C has for it.
  def self.read_booking_rules(bytes)
    min_length, max_length, max_per_day, max_idle_time, max_days_ahead = bytes.unpack('ddQdQ')
    BookingRules.new(
      min_length: min_length,
      max_length: max_length,
      max_per_day: max_per_day,
      max_idle_time: max_idle_time,
      max_days_ahead: max_days_ahead,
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

  # How a job was measured.
  JobDataInfo = Struct.new(
    # Zero-terminated text the data own, valid until they are freed.
    :job_id,
    :meas_level,
    :meas_return,
    # How many times each circuit was run.
    :shots,
    :measurement_count,
    keyword_init: true
  )

  # Makes JobDataInfo of the bytes C has for it.
  def self.read_job_data_info(bytes)
    job_id, meas_level, meas_return, shots, measurement_count = bytes.unpack('JllQJ')
    JobDataInfo.new(
      job_id: read_text(job_id),
      meas_level: get_choice(MEAS_LEVEL, meas_level),
      meas_return: get_choice(MEAS_RETURN_TYPE, meas_return),
      shots: shots,
      measurement_count: measurement_count,
    )
  end

  # One measurement of a circuit.
  Measurement = Struct.new(
    # The place of the circuit in the job, from 0.
    :circuit,
    # The number that the backend's owners know the qubit by, as 12 of `q12`.
    :qubit,
    # The bit of the circuit that it was measured into.
    :clbit,
    # At `QRACE_MEAS_RAW`, the frequency that the signal is still at, in Hz; 0 at the others.
    :frequency,
    # At `QRACE_MEAS_RAW`, the seconds from where the phase of that frequency is zero to the
    # first point; 0 at the others.
    :start,
    keyword_init: true
  )

  # Makes Measurement of the bytes C has for it.
  def self.read_measurement(bytes)
    circuit, qubit, clbit, frequency, start = bytes.unpack('JqJdd')
    Measurement.new(
      circuit: circuit,
      qubit: qubit,
      clbit: clbit,
      frequency: frequency,
      start: start,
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

  # A group of users with time on the backends of a cloud.
  Project = Struct.new(
    # Zero-terminated text the projects own, valid until they are freed, as are the two below.
    :id,
    :name,
    # It may be empty text.
    :description,
    # Whether it is the one that a user has to themselves.
    :is_personal,
    # Whether it may run jobs.
    :is_active,
    # Whether its jobs may have pulses of their own.
    :is_pulse_allowed,
    # The seconds left on the backends, which its last job may have made negative.
    :qpu_seconds,
    keyword_init: true
  )

  # Makes Project of the bytes C has for it.
  def self.read_project(bytes)
    id, name_, description, is_personal, is_active, is_pulse_allowed, qpu_seconds = bytes.unpack('JJJCCCx5d')
    Project.new(
      id: read_text(id),
      name: read_text(name_),
      description: read_text(description),
      is_personal: (is_personal != 0),
      is_active: (is_active != 0),
      is_pulse_allowed: (is_pulse_allowed != 0),
      qpu_seconds: qpu_seconds,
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

  # What a user asked a cloud for, and what became of it.
  Request = Struct.new(
    # Zero-terminated text the requests own, valid until they are freed, as is each below.
    :id,
    # What it asks for, as the cloud names it: `time`, `new-project`, `pulses` or `membership`.
    :kind,
    # The name of the project it is about.
    :project_name,
    # The seconds that it asks for, or 0 if it is for something else.
    :qpu_seconds,
    # Why, as its user said.
    :reason,
    :status,
    # What the one who decided had to say, or empty text.
    :answer,
    # The seconds that it was granted, or 0.
    :granted_qpu_seconds,
    # In seconds since 1970, in UTC.
    :created_at,
    keyword_init: true
  )

  # Makes Request of the bytes C has for it.
  def self.read_request(bytes)
    id, kind, project_name, qpu_seconds, reason, status, answer, granted_qpu_seconds, created_at = bytes.unpack('JJJdJlx4Jdd')
    Request.new(
      id: read_text(id),
      kind: read_text(kind),
      project_name: read_text(project_name),
      qpu_seconds: qpu_seconds,
      reason: read_text(reason),
      status: get_choice(REQUEST_STATUS, status),
      answer: read_text(answer),
      granted_qpu_seconds: granted_qpu_seconds,
      created_at: created_at,
    )
  end
end
