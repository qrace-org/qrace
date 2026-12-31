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
  # What the library calls the measurement levels that Qiskit numbers, and the returns that it names.
  MEAS_LEVELS = { 0 => :raw, 1 => :kerneled, 2 => :classified }.freeze
  MEAS_RETURNS = { single: :single, avg: :average }.freeze
  private_constant :MEAS_LEVELS, :MEAS_RETURNS

  # How far a job is, which is one of `:queued`, `:running`, `:done`, `:cancelled` and `:failed`.
  module JobStatus
    FINAL = %i[done cancelled failed].freeze
    private_constant :FINAL

    # Says whether a job of this status has ended, and stays as it is.
    def self.final?(status) = FINAL.include?(status)
  end

  # A server that runs circuits on quantum computers.
  class Provider
    # Reaches the cloud at `url`, such as `https://cloud.example.com/api/v1`, with a `token` that its page Tokens gave.
    def initialize(url, token:)
      @handle = QraceLayer.provider_new(url, token)
    end

    # Reaches the runner at `url` itself, with no cloud in between. Its admin registered this program's public key
    # under the name `client`. `key_file` is the PEM file of the private key, which signs each request and is never sent.
    def self.with_key(url, client:, key_file:)
      wrap(QraceLayer.provider_new_with_key(url, client, key_file.to_s))
    end

    # Makes a provider of what the library has for one.
    def self.wrap(handle) # :nodoc:
      allocate.tap { |provider| provider.instance_variable_set(:@handle, handle) }
    end

    # Gives the same runner for one of the client's own users, whose jobs no other user sees.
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

    # Lists the projects of the token's user, by name. The token must be for no project, as for `requests` and
    # `create_time_request`.
    def projects = Project.read_all(QraceLayer.provider_get_projects(@handle))

    # Lists what the token's user asked for, the newest first, with the answers.
    def requests = Request.read_all(QraceLayer.provider_get_requests(@handle))

    # Asks the administrators for `qpu_seconds` more for a project, for a reason that they read, and gives the id of the
    # request. Their answer is in `requests`, once they have decided.
    def create_time_request(project_id, qpu_seconds, reason)
      QraceLayer.provider_create_time_request(@handle, project_id, qpu_seconds, reason)
    end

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
    #
    # `meas_level` is 2 for the bits of each shot, 1 for their points in the IQ plane, and 0 for the signal itself.
    # `meas_return` is `:single` for each shot or `:avg` for their mean. Points come of each shot if it is left out. The
    # signal comes as the mean only, and bits of each shot only.
    #
    # `project_id` is the project whose time the job takes. A token that is for a project says it already.
    def run(circuits, shots: nil, meas_level: 2, meas_return: nil, project_id: nil)
      options = make_options(shots, meas_level, meas_return)
      QraceLayer.run_options_set_project_id(options, project_id) unless project_id.nil?
      list = QraceLayer.circuits_new
      Array(circuits).each { |circuit| QraceLayer.circuits_add(list, circuit.handle) }
      Job.new(QraceLayer.backend_run(@handle, list, options))
    ensure
      list&.close
      options&.close
    end

    # Asks the cloud what the backend allows in a booking.
    def booking_rules = BookingRules.new(**QraceLayer.backend_get_booking_rules(@handle).to_h)

    # Lists the bookings of the backend that have not ended, by when they start.
    def bookings = Booking.read_all(QraceLayer.backend_get_bookings(@handle))

    # Lists those of `bookings` that are the token's user's own.
    def my_bookings = Booking.read_all(QraceLayer.backend_get_my_bookings(@handle))

    # Books the backend from one Time to another, and gives the id of the booking. Meanwhile it runs only the jobs of the
    # token's user. The token must be for no project, as for `change_booking` and `cancel_booking`.
    def create_booking(starts_at, ends_at)
      seconds = [Times.get_seconds(starts_at, 'starts_at'), Times.get_seconds(ends_at, 'ends_at')]
      QraceLayer.backend_create_booking(@handle, *seconds)
    end

    # Moves a booking that has not started to other times. One that cannot be moved there stays as it is.
    def change_booking(booking_id, starts_at, ends_at)
      seconds = [Times.get_seconds(starts_at, 'starts_at'), Times.get_seconds(ends_at, 'ends_at')]
      QraceLayer.backend_change_booking(@handle, booking_id, *seconds)
    end

    # Cancels a booking that has not started.
    def cancel_booking(booking_id) = QraceLayer.backend_cancel_booking(@handle, booking_id)

    # Gives the memory of the backend back now, and not once nothing holds it.
    def close = @handle.close

    def inspect = "#<#{self.class} #{name}>"

    private

    def make_options(shots, meas_level, meas_return)
      level = get_choice(MEAS_LEVELS, meas_level, 'meas_level')
      kind = get_choice(MEAS_RETURNS, meas_return, 'meas_return') unless meas_return.nil?
      options = QraceLayer.run_options_new
      QraceLayer.run_options_set_shots(options, shots) unless shots.nil?
      QraceLayer.run_options_set_meas_level(options, level)
      QraceLayer.run_options_set_meas_return(options, kind) unless kind.nil?
      options
    end

    def get_choice(choices, value, name)
      choices.fetch(value) do
        raise ArgumentError, "`#{name}` must be one of #{choices.keys.map(&:inspect).join(', ')}, not #{value.inspect}"
      end
    end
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

    # Waits until the job has ended, and gets all that it measured: also at level 2, the points behind the bits.
    def data
      wait
      JobData.new(QraceLayer.job_get_data(@handle))
    end

    # Waits until the job has ended, and saves all that it measured to a `.npz` file, over any file at `path`.
    # `JobData.read` reads the file, and so does numpy.
    def save_data(path)
      wait
      QraceLayer.job_save_data(@handle, path.to_s)
    end

    # Asks the backend to cancel the job.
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

  # What the circuits of a job measured. Each is asked for by its place in the job, from 0.
  class JobResult
    def initialize(handle) # :nodoc:
      @handle = handle
    end

    # Says how many times each circuit was run.
    def shots = QraceLayer.job_result_get_shots(@handle)

    # Says how far the backend worked out what it measured: 0, 1 or 2.
    def meas_level = MEAS_LEVELS.key(QraceLayer.job_result_get_meas_level(@handle))

    # Gives how many shots of a circuit measured each value of its bits, at level 2, as `SimulationResult#get_counts`
    # does.
    def get_counts(circuit = 0) = Counts.read(QraceLayer.job_result_get_counts(@handle, circuit))

    # Lists the value of the bits of a circuit in each shot, in the order they were run, at level 2.
    def get_memory(circuit = 0) = QraceLayer.job_result_get_memory(@handle, circuit).split("\n", -1)

    # Lists the points of each measured bit of a circuit, the lowest bit first, at levels 1 and 0. A bit has a Complex
    # for each shot, or only their mean; at level 0, the signal at each nanosecond.
    def get_points(circuit = 0)
      count = QraceLayer.job_result_get_measured_bit_count(@handle, circuit)
      Array.new(count) { |bit| Qrace.read_complex_numbers(QraceLayer.job_result_get_points(@handle, circuit, bit)) }
    end

    # Gives the memory of the result back now, and not once nothing holds it.
    def close = @handle.close

    def inspect = "#<#{self.class} of #{shots} shots>"
  end

  # All that a job measured, whatever its level: the points of each measurement, or the signal itself.
  class JobData
    attr_reader :handle # :nodoc:
    # The id of the job.
    attr_reader :job_id
    # How far the backend was asked to work out what it measured: 0, 1 or 2.
    attr_reader :meas_level
    # Whether there is a point for each shot, `:single`, or only their mean, `:avg`.
    attr_reader :meas_return
    # How many times each circuit was run.
    attr_reader :shots

    def initialize(handle) # :nodoc:
      @handle = handle
      info = QraceLayer.job_data_get_info(handle)
      @job_id = info.job_id
      @meas_level = MEAS_LEVELS.key(info.meas_level)
      @meas_return = MEAS_RETURNS.key(info.meas_return)
      @shots = info.shots
      @measurement_count = info.measurement_count
    end

    # Reads a file that `Job#save_data` wrote.
    def self.read(path) = new(QraceLayer.job_data_read(path.to_s))

    # Lists the measurements of the first circuit in the order they were made, then those of the second.
    def measurements = Array.new(@measurement_count) { |index| Measurement.new(self, index) }

    # Gives the memory of the data back now, and not once nothing holds it.
    def close = @handle.close

    def inspect = "#<#{self.class} of #{job_id}>"
  end

  # What one measurement of a circuit gave.
  class Measurement
    # The place of the circuit in the job, from 0.
    attr_reader :circuit
    # The number that the backend's owners know the qubit by, as 12 of `q12`.
    attr_reader :qubit
    # The bit of the circuit that it was measured into.
    attr_reader :clbit
    # At level 0, the frequency that the signal is still at, in Hz. It is nil at the others.
    attr_reader :frequency
    # At level 0, the seconds from where the phase of `frequency` is zero to the first point. It is nil at the others.
    attr_reader :start

    def initialize(data, index) # :nodoc:
      @data = data
      @index = index
      info = QraceLayer.job_data_get_measurement(data.handle, index)
      @circuit = info.circuit
      @qubit = info.qubit
      @clbit = info.clbit
      return unless data.meas_level.zero?

      @frequency = info.frequency
      @start = info.start
    end

    # Lists a Complex for each shot, or only their mean; at level 0, the signal at each nanosecond. They are read
    # from the JobData that the measurement is of, which must not have been closed.
    def points = Qrace.read_complex_numbers(QraceLayer.job_data_get_points(@data.handle, @index))

    def inspect = "#<#{self.class} of qubit #{qubit}>"
  end
end
