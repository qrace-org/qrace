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

module Qrace
  # How far a job is, which is one of `:queued`, `:running`, `:done`, `:cancelled` and `:failed`.
  module JobStatus
    FINAL = %i[done cancelled failed].freeze
    private_constant :FINAL

    # Says whether a job of this status has ended, and stays as it is.
    def self.final?(status) = FINAL.include?(status)
  end

  # A server that runs circuits on quantum computers.
  class Provider
    # Reaches the server at `url`, with the `token` it asks for, if it asks for one.
    def initialize(url, token: nil)
      @handle = QraceLayer.provider_new(url, token)
    end

    # Reaches the backend at `url` itself, with no frontend in between. Its admin registered this program's public key
    # under the name `client`. `key_file` is the PEM file of the private key, which signs each request and is never sent.
    def self.with_key(url, client:, key_file:)
      wrap(QraceLayer.provider_new_with_key(url, client, key_file.to_s))
    end

    # Makes a provider of what the library has for one.
    def self.wrap(handle) # :nodoc:
      allocate.tap { |provider| provider.instance_variable_set(:@handle, handle) }
    end

    # Gives the same backend for one of the client's own users, whose jobs no other user sees.
    def for_user(user) = Provider.wrap(QraceLayer.provider_get_for_user(@handle, user))

    # Lists the quantum computers of the server.
    def backends
      list = QraceLayer.provider_get_backends(@handle)
      count = QraceLayer.backends_get_count(list)
      Array.new(count) { |index| Backend.new(QraceLayer.backends_get_backend(list, index)) }
    ensure
      list&.close
    end

    # Gets the quantum computer of a name.
    def get_backend(name) = Backend.new(QraceLayer.provider_get_backend(@handle, name))

    # Gets a job by its id, such as one that another program sent.
    def job(job_id) = Job.new(QraceLayer.provider_get_job(@handle, job_id))

    # Gives the memory of the provider back now, and not once nothing holds it.
    def close = @handle.close
  end

  # A quantum computer, as the server described it when it was asked for.
  class Backend
    attr_reader :name, :version, :description, :num_qubits

    def initialize(handle) # :nodoc:
      @handle = handle
      info = QraceLayer.backend_get_info(handle)
      @name = info.name
      @version = info.version
      @description = info.description
      @num_qubits = info.num_qubits
      @is_online = info.is_online
      @is_simulator = info.is_simulator
    end

    # Says whether it took jobs when it was asked for.
    def online? = @is_online

    # Says whether it is a simulator, not a device.
    def simulator? = @is_simulator

    # Asks the server for the gates of the backend and the qubits it couples, to `transpile` a circuit to.
    def target = Target.wrap(QraceLayer.backend_get_target(@handle))

    # Sends a circuit, or a list of them, as one job, without waiting for it. Each is run `shots` times: 1024 if left
    # out.
    #
    # Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits that it does not couple:
    # `transpile` a circuit to `target` first.
    def run(circuits, shots: nil)
      options = QraceLayer.run_options_new
      QraceLayer.run_options_set_shots(options, shots) unless shots.nil?
      list = QraceLayer.circuits_new
      Array(circuits).each { |circuit| QraceLayer.circuits_add(list, circuit.handle) }
      Job.new(QraceLayer.backend_run(@handle, list, options))
    ensure
      list&.close
      options&.close
    end

    # Gives the memory of the backend back now, and not once nothing holds it.
    def close = @handle.close

    def inspect = "#<#{self.class} #{name}>"
  end

  # Circuits that a server was sent to run.
  class Job
    # A job can take hours, and Ruby heeds an interrupt only between two calls of the library.
    WAIT_SECONDS = 1.0
    private_constant :WAIT_SECONDS

    # What the server knows the job by, for `Provider#job`.
    attr_reader :job_id

    def initialize(handle) # :nodoc:
      @handle = handle
      @job_id = QraceLayer.job_get_id(handle)
    end

    # Asks the server how far the job is: see JobStatus.
    def status = QraceLayer.job_get_status(@handle)

    # Waits until the job has ended, or for `timeout` seconds, and gives how far it is then. A job that has not ended
    # is no failure: it may be waited for again.
    def wait(timeout: nil)
      check_timeout(timeout)
      deadline = read_clock + timeout unless timeout.nil?
      loop do
        seconds = deadline ? (deadline - read_clock).clamp(0, WAIT_SECONDS) : WAIT_SECONDS
        # Therefore don't be anxious for tomorrow, for tomorrow will be anxious for itself.
        # (Matthew 6:34)
        status = QraceLayer.job_wait(@handle, seconds)
        return status if JobStatus.final?(status) || (deadline && read_clock >= deadline)
      end
    end

    # Waits until the job has ended, and gives what its circuits measured. A job that failed or was cancelled raises
    # an Error with the reason.
    def result
      wait
      JobResult.new(QraceLayer.job_get_result(@handle))
    end

    # Asks the backend to cancel the job. At a frontend, only the program that sent a job can.
    def cancel = QraceLayer.job_cancel(@handle)

    # Gives the memory of the job back now, and not once nothing holds it. The job itself goes on.
    def close = @handle.close

    def inspect = "#<#{self.class} #{job_id}>"

    private

    def check_timeout(timeout)
      return if timeout.nil?
      raise TypeError, "`timeout` must be a number, not #{timeout.class}" unless timeout.is_a?(Numeric)
      raise ArgumentError, "`timeout` must be 0 seconds or more, not #{timeout}" unless timeout >= 0
    end

    def read_clock = Process.clock_gettime(Process::CLOCK_MONOTONIC)
  end

  # What the circuits of a job measured.
  class JobResult
    # How many times each circuit was run.
    attr_reader :shots

    def initialize(handle) # :nodoc:
      @shots = QraceLayer.job_result_get_shots(handle)
      count = QraceLayer.job_result_get_circuit_count(handle)
      @counts = Array.new(count) { |index| Counts.read(QraceLayer.job_result_get_counts(handle, index)).freeze }
    ensure
      handle.close
    end

    # Gives how many shots of the circuit at `circuit`, from 0, measured each value of its bits, as
    # `SimulationResult#get_counts` does.
    def get_counts(circuit = 0)
      unless (0...@counts.length).cover?(circuit)
        raise IndexError, "there is no circuit #{circuit} of the #{@counts.length} of the job"
      end

      @counts[circuit]
    end
  end
end
