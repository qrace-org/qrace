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

# A minimal quantum backend: calibrates a chip, and runs OpenQASM 3 programs sent to it over HTTP.
#
#     ruby backend.rb CHIP_FOLDER [PORT] [CLUSTER_ADDRESS SPI_PORT]
#
# Without the address of a cluster and the port of the SPI rack that biases the coupler, it starts a twin of the chip.

require 'json'
require 'socket'
require 'uri'

require 'qrace/control'
require 'qrace/tuner'

QUBITS = %w[q06 q07].freeze
COUPLERS = ['q06_q07'].freeze
CLUSTER = 'cluster0'
LAST_NODE = 'cz_local_phases'
READOUT_SHOTS = 200
UNMEASURED = 'a program must measure each bit of c'
EMPTY_DEVICE = '{"name": "chip", "elements": {}, "edges": {}}'
HEADER = %(OPENQASM 3;\ndefcalgrammar "openpulse";\ninclude "device.inc";\n)
READ_ZEROS = 'bit[2] c; reset $0; reset $1; c[0] = measure $0; c[1] = measure $1;'
READ_ONES = 'bit[2] c; reset $0; reset $1; x $0; x $1; c[0] = measure $0; c[1] = measure $1;'
REASONS = { 200 => 'OK', 201 => 'Created', 202 => 'Accepted', 400 => 'Bad Request', 404 => 'Not Found' }.freeze

# The chip: its calibrations, as OpenPulse, and the cluster that plays them.
class Device
  attr_reader :properties

  # Reads what is known of the chip before it is calibrated.
  def initialize(folder, address, spi_port)
    @address = address
    @spi_port = spi_port
    @device_config = Qrace::Tuner::DeviceConfig.from_file("#{folder}/device_config.toml")
    @node_config = Qrace::Tuner::NodeConfig.from_file("#{folder}/node_config.toml")
    @spi_config = Qrace::Tuner::SpiConfig.from_file("#{folder}/spi_config.toml")
    @tuner_hardware = Qrace::Tuner::HardwareConfig.from_file("#{folder}/hardware.json")
    @hardware = Qrace::Control::HardwareConfig.from_file("#{folder}/hardware.json")
    @properties = '{}'
    @calibrations = ''
  end

  # Tunes the qubits and their CZ, then the readout that tells a 0 from a 1.
  def calibrate
    Qrace::Tuner::Session.open(
      qubits: QUBITS,
      couplers: COUPLERS,
      device_config: @device_config,
      node_config: @node_config,
      spi_config: @spi_config,
      spi_port: @spi_port,
      hardware_config: @tuner_hardware,
      clusters: { CLUSTER => @address }
    ) do |session|
      session.tune(LAST_NODE)
      @properties = session.device_state.to_json
      @calibrations = session.device_file
    end
    calibrate_readout
  end

  # Has each `measure` give a bit, by the line halfway between the points of 0 and of 1.
  def calibrate_readout
    zeros = run(HEADER + READ_ZEROS, READOUT_SHOTS)
    ones = run(HEADER + READ_ONES, READOUT_SHOTS)
    QUBITS.each_index do |index|
      zero = get_mean(zeros[index].points)
      one = get_mean(ones[index].points)
      rotation = -(one - zero).arg
      threshold = ((zero + one) / 2 * Complex.polar(1, rotation)).real
      @calibrations = set_threshold(@calibrations, index, rotation, threshold)
    end
  end

  # Runs a program, and gives what it measured into each bit of its register `c`.
  def run(program, shots)
    compiled = Qrace::Control.compile(
      program,
      device: Qrace::Control::DeviceConfig.from_json(EMPTY_DEVICE),
      hardware: @hardware,
      repetitions: shots,
      includes: { 'device.inc' => @calibrations }
    )
    results = Qrace::Control::Cluster.connect(@address) { |cluster| cluster.run(compiled.clusters[CLUSTER]) }
    bits = Array.new(results.size) { |index| results["c[#{index}]"] }
    raise ArgumentError, UNMEASURED if bits.empty? || bits.include?(nil)

    bits.map(&:values)
  end
end

# The jobs, and the one worker that does them in turn, as the chip does one thing at a time.
class Backend
  attr_reader :device, :jobs, :queue

  # Calibrates the device before any job.
  def initialize(device)
    @device = device
    @jobs = []
    @queue = Queue.new
    @queue << device.method(:calibrate)
    Thread.new { loop { work } }
  end

  # Does the next task of the queue.
  def work
    @queue.pop.call
  rescue StandardError => e
    warn "a calibration failed: #{e.message}"
  end

  # Puts a program in the queue.
  def add_job(program, shots)
    job = { job_id: @jobs.size, status: 'pending' }
    @jobs << job
    @queue << -> { run_job(job, program, shots) }
    job
  end

  # Runs a job's program, and keeps its counts, or why it has none.
  def run_job(job, program, shots)
    @jobs[job[:job_id]] = job.merge(status: 'executing')
    result = { status: 'successful', counts: count_bits(@device.run(program, shots)) }
  rescue StandardError => e
    result = { status: 'failed', error: e.message }
  ensure
    @jobs[job[:job_id]] = job.merge(result)
  end
end

# Serves the chip that the command line names.
def main
  folder, port, address, spi_port = ARGV
  port = Integer(port || 8000)
  return serve(Device.new(folder, address, spi_port), port) if address

  chip = Qrace::Control::Chip.from_file("#{folder}/chip.toml")
  wiring = Qrace::Control::Wiring.from_file("#{folder}/wiring.toml")
  Qrace::Control::Twin.start(chip, wiring, cluster: CLUSTER) do |twin|
    serve(Device.new(folder, twin.cluster_address, twin.rack_addresses.fetch('spi')), port)
  end
end

# Answers requests until the program is stopped.
def serve(device, port)
  backend = Backend.new(device)
  server = TCPServer.new('127.0.0.1', port)
  puts "listening on http://localhost:#{port}"
  loop do
    client = server.accept
    handle(backend, client)
  rescue StandardError => e
    warn "a request failed: #{e.message}"
  ensure
    client&.close
  end
end

# Reads a request, and sends the answer to it, as JSON.
def handle(backend, client)
  method, target = client.gets.to_s.split
  return unless target

  length = 0
  while (header = client.gets.to_s.chomp) != ''
    name, value = header.split(':', 2)
    length = value.to_i if name.casecmp?('Content-Length')
  end
  status, value = answer(backend, method, target, client.read(length))
  body = value.is_a?(String) ? value : JSON.generate(value)
  client.write("HTTP/1.1 #{status} #{REASONS[status]}\r\nContent-Type: application/json\r\n" \
               "Content-Length: #{body.bytesize}\r\nConnection: close\r\n\r\n#{body}")
end

# Gives the status of the answer to a request, and its value, or that as JSON.
def answer(backend, method, target, body)
  path, query = target.split('?', 2)
  case [method, path]
  in ['POST', '/jobs']
    shots = URI.decode_www_form(query.to_s).to_h.fetch('shots', '1000')
    return [400, { error: "shots is no number: #{shots}" }] unless shots.match?(/\A\d+\z/)

    [201, backend.add_job(body.force_encoding('UTF-8'), shots.to_i)]
  in ['POST', '/recalibration/init']
    backend.queue << backend.device.method(:calibrate)
    [202, { status: 'pending' }]
  in ['GET', '/health']
    [200, { status: 'ok' }]
  in ['GET', '/dynamic-properties']
    [200, backend.device.properties]
  in ['GET', %r{\A/jobs/\d+\z}] if backend.jobs[path.delete_prefix('/jobs/').to_i]
    [200, backend.jobs[path.delete_prefix('/jobs/').to_i]]
  else
    [404, { error: "there is no #{path}" }]
  end
end

# Has a qubit's readout turned, and compared with a threshold, by the cluster itself.
def set_threshold(calibrations, qubit, rotation, threshold)
  calibrations.sub(/capture_v1\((q#{qubit}_acquire, \w+)\)/, "capture_v2(\\1, #{rotation}, #{threshold})")
end

# Gives the middle of the points of all shots.
def get_mean(points)
  points.sum / points.size
end

# Counts the shots of each outcome. Bit 0 is the last character, as in Qiskit.
def count_bits(bits)
  bits.map { |values| values.bits.map(&:to_i) }.reverse.transpose.map(&:join).tally
end

main
