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


require 'utils/two_qubits'

# A rack of the emulator, mirroring tests/test_spirack.py of the Python package.
class SpiRackTest < Minitest::Test
  S4G = 2
  D5A = 4

  # One coupler, on the S4g, with a quick ramp.
  SPI_CONFIG = <<~TOML
    [q0_q1]
    spi_module_number = 2
    dac_name = "dac1"
    ramp_rate = 1.0
    ramp_max_step = 1e-3
  TOML

  def test_a_current_and_a_voltage_are_set_and_read_back
    connect do |rack|
      rack.set_current(S4G, 1, 12.5e-3)
      rack.set_voltage(D5A, 9, -1.0)

      assert_in_delta 12.5e-3, rack.get_current(S4G, 1), 1e-12
      assert_equal(-1.0, rack.get_voltage(D5A, 9))
      assert_equal({ S4G => :s4g, D5A => :d5a }, rack.get_modules)
    end
  end

  def test_a_couplers_current_is_set_by_its_name
    connect do |rack|
      rack.add_couplers(SPI_CONFIG)

      rack.set_coupler_current('q0_q1', 1.5e-3)

      assert_in_delta 1.5e-3, rack.get_coupler_current('q0_q1'), 1e-6
      assert_equal rack.get_current(S4G, 1), rack.get_coupler_current('q0_q1')
      assert_raises(Qrace::Control::Error) { rack.set_coupler_current('q0_q1', 4e-3) }
    end
  end

  def test_the_controller_reports_its_version_temperature_and_batteries
    connect do |rack|
      positive, negative = rack.get_battery_voltages

      assert_equal ['v1.0', 25.0], [rack.get_firmware_version, rack.get_temperature]
      assert_in_delta 6.0, positive, 2e-3
      assert_in_delta(-6.0, negative, 2e-3)
    end
  end

  def test_a_span_changes_and_keeps_the_value
    connect do |rack|
      rack.set_voltage(D5A, 0, 1.5)

      rack.set_span(D5A, 0, :range_2v_bi)

      assert_equal [:range_2v_bi, 1.5, 4.0 / (2**18)],
                   [rack.get_span(D5A, 0), rack.get_voltage(D5A, 0), rack.get_stepsize(D5A, 0)]
      assert_equal :range_max_bi, rack.get_span(S4G, 0)
      assert_raises(ArgumentError) { rack.set_span(D5A, 0, :span_2v_bi) }
    end
  end

  def test_a_ramp_takes_its_time_and_other_threads_run_meanwhile
    connect do |rack|
      rack.set_ramp(D5A, 2, Qrace::Control::Ramp.new(rate: 10.0, max_step: 0.1))
      tick_count = 0
      ticker = Thread.new { loop { sleep(0.01) && (tick_count += 1) } }

      elapsed = measure { rack.set_voltage(D5A, 2, 3.0) }
      ticker.kill

      assert_includes 0.3..3.0, elapsed
      assert_operator tick_count, :>, 5
      assert_equal Qrace::Control::Ramp.new(rate: 10.0, max_step: 0.1), rack.get_ramp(D5A, 2)
      assert_nil rack.get_ramp(D5A, 3)
      rack.clear_ramp(D5A, 2)
      assert_nil rack.get_ramp(D5A, 2)
    end
  end

  def test_a_ramp_is_stopped_from_another_thread
    connect do |rack|
      rack.set_ramp(S4G, 0, Qrace::Control::Ramp.new(rate: 20e-3, max_step: 1e-4))
      rack.stop_ramp
      stopper = stop_when_ramping(rack) { rack.stop_ramp }

      error = assert_raises(Qrace::Control::Error) { rack.set_current(S4G, 0, 40e-3) }
      stopper.join

      assert_equal :stopped, error.kind
      refute_predicate rack, :ramping?
      assert_includes 0.0..10e-3, rack.get_current(S4G, 0)
    end
  end

  def test_an_interrupt_stops_a_ramp_and_is_raised
    connect do |rack|
      rack.set_ramp(D5A, 1, Qrace::Control::Ramp.new(rate: 1.0, max_step: 0.01))
      interrupted = Thread.current
      stopper = stop_when_ramping(rack) { interrupted.raise(Interrupt) }

      elapsed = measure { assert_raises(Interrupt) { rack.set_voltage(D5A, 1, 3.0) } }
      stopper.join

      assert_operator elapsed, :<, 1.0
      refute_predicate rack, :ramping?
      assert_includes 0.0..1.0, rack.get_voltage(D5A, 1)
    end
  end

  def test_an_interrupt_of_a_call_that_waits_for_a_ramp_stops_the_ramp
    connect do |rack|
      rack.set_ramp(D5A, 1, Qrace::Control::Ramp.new(rate: 1.0, max_step: 0.01))
      interrupted = Thread.current
      stopper = stop_when_ramping(rack) { interrupted.raise(Interrupt) }
      ramp = Thread.new { assert_raises(Qrace::Control::Error) { rack.set_voltage(D5A, 1, 3.0) }.kind }
      wait_for_ramp(rack)

      assert_raises(Interrupt) { rack.get_voltage(D5A, 2) }

      assert_equal :stopped, ramp.value
      stopper.join
    end
  end

  def test_a_close_waits_for_the_ramp_which_can_still_be_stopped
    connect do |rack|
      rack.set_ramp(D5A, 1, Qrace::Control::Ramp.new(rate: 1.0, max_step: 0.01))
      ramp = Thread.new { assert_raises(Qrace::Control::Error) { rack.set_voltage(D5A, 1, 3.0) }.kind }
      wait_for_ramp(rack)
      closer = Thread.new { rack.close }
      sleep(0.05)

      assert_predicate rack, :ramping?
      assert_predicate closer, :alive?
      rack.stop_ramp

      assert_equal :stopped, ramp.value
      closer.join
      refute_predicate rack, :ramping?
    end
  end

  def test_every_dac_goes_to_zero
    connect do |rack|
      rack.set_current(S4G, 3, -20e-3)
      rack.set_voltage(D5A, 15, 3.5)

      rack.set_dacs_zero

      assert_equal [0.0, 0.0], [rack.get_current(S4G, 3), rack.get_voltage(D5A, 15)]
    end
  end

  def test_what_cannot_be_done_is_refused
    connect do |rack|
      error = assert_raises(Qrace::Control::Error) { rack.set_voltage(S4G, 0, 0.0) }

      assert_equal :invalid_input, error.kind
      assert_equal 'invalid input: module 2 is an S4g, which outputs currents, not voltages', error.message
      assert_raises(RangeError) { rack.set_current(-1, 0, 0.0) }
      assert_raises(TypeError) { rack.set_current(S4G, 0, 'much') }
      assert_raises(ArgumentError) { rack.add_spi_module(5, :s5g) }
      rack.close
      assert_raises(IOError) { rack.get_temperature }
    end
    error = assert_raises(Qrace::Control::Error) { Qrace::Control::SpiRack.connect('/dev/qrace-control-no-such-port') }
    assert_equal :connection, error.kind
  end

  private

  # A rack with an S4g and a D5a, on the serial port that the emulator makes.
  def connect
    Emulator.start('spirack') do |port|
      Qrace::Control::SpiRack.connect(port, timeout: 5) do |rack|
        rack.add_spi_module(S4G, :s4g)
        rack.add_spi_module(D5A, :d5a)
        yield rack
      end
    end
  end

  # Waits until the rack ramps, or fails.
  def wait_for_ramp(rack)
    deadline = Process.clock_gettime(Process::CLOCK_MONOTONIC) + 5
    until rack.ramping?
      flunk 'no ramp started' if Process.clock_gettime(Process::CLOCK_MONOTONIC) > deadline
      sleep(0.001)
    end
  end

  # Calls the block from another thread, a little into the next ramp of the rack.
  def stop_when_ramping(rack)
    Thread.new do
      wait_for_ramp(rack)
      sleep(0.06)
      yield
    end
  end

  def measure
    start = Process.clock_gettime(Process::CLOCK_MONOTONIC)
    yield
    Process.clock_gettime(Process::CLOCK_MONOTONIC) - start
  end
end
