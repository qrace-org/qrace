# This code is part of rfqontrol.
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

require 'timeout'
require 'utils/two_qubits'

# What the generated layer does that the package does not show.
class LayerTest < Minitest::Test
  # A program that takes a while to read.
  LONG = %(include "stdgates.inc"; qubit q; #{'x q; ' * 100_000}).freeze

  def test_the_library_that_is_loaded_says_the_version_of_its_source
    assert_equal RfqontrolLayer::VERSION, RfqontrolLayer.get_version
    assert_equal RfqontrolTwinLayer::VERSION, RfqontrolTwinLayer.get_version
  end

  def test_a_handle_that_is_closed_is_refused_and_may_be_closed_again
    options = RfqontrolLayer.conversion_options_new
    2.times { options.close }

    assert_raises(IOError) { RfqontrolLayer.conversion_options_set_time_step(options, 1e-9) }
  end

  def test_a_handle_of_another_class_or_a_copy_is_refused
    assert_raises(TypeError) { RfqontrolLayer.device_config_to_json(TwoQubits::HARDWARE.handle) }
    assert_raises(TypeError) { TwoQubits::DEVICE.handle.dup }
  end

  def test_calls_on_one_handle_are_done_one_after_the_other
    options = RfqontrolLayer.conversion_options_new
    done = Thread::Queue.new

    threads = [LONG, TwoQubits::ONE].map do |program|
      Thread.new do
        RfqontrolLayer.convert_to_schedule(program, options)
        done << program.length
      end.tap { sleep(0.003) }
    end
    threads.each(&:join)

    assert_equal [LONG.length, TwoQubits::ONE.length], Array.new(2) { done.pop }
  end

  def test_a_handle_is_closed_once_the_call_that_uses_it_is_done
    options = RfqontrolLayer.conversion_options_new
    done = Thread::Queue.new
    user = Thread.new do
      RfqontrolLayer.convert_to_schedule(LONG, options)
      done << :used
    end
    sleep(0.003)
    waiter = Thread.new { assert_raises(IOError) { RfqontrolLayer.convert_to_schedule(LONG, options) } }
    sleep(0.003)

    options.close
    done << :closed

    [user, waiter].each(&:join)
    assert_equal [:used, :closed], Array.new(2) { done.pop }
  end

  def test_a_call_that_is_interrupted_lets_go_of_its_handles
    options = RfqontrolLayer.conversion_options_new

    assert_raises(Timeout::Error) do
      Timeout.timeout(0.001) { RfqontrolLayer.convert_to_schedule(LONG, options) }
    end

    # It would wait for ever for a handle that was not let go of.
    options.close
  end

  def test_what_interrupts_a_thread_waits_until_its_call_is_done
    caller = Thread.current
    is_done = false

    assert_raises(Interrupt) do
      RfqontrolLayer.call([]) do
        Thread.new { caller.raise(Interrupt) }.join
        is_done = true
      end
    end

    assert is_done
  end

  def test_a_text_is_no_number
    error = assert_raises(TypeError) { RfqontrolLayer.operation_idle_pulse('0.5') }

    assert_equal '`duration` must be a number, not String', error.message
  end

  def test_the_modules_of_a_rack_are_read
    TwoQubits.start_twin do |twin|
      rack = RfqontrolLayer.spi_rack_connect(twin.rack_addresses.values.first, 1000)
      RfqontrolLayer.spi_rack_add_spi_module(rack, 1, :s4g)

      modules = RfqontrolLayer.spi_rack_get_modules(rack).modules

      assert_equal [[1, :s4g]], modules.map(&:to_a)
      rack.close
    end
  end

  def test_a_child_process_does_not_free_what_its_parent_has
    finalizer = RfqontrolLayer::NativeHandle.make_finalizer(->(_address) { exit!(false) }, 1)

    child = fork { finalizer.call }

    assert_predicate Process.wait2(child).last, :success?
  end

  def test_results_are_given_back_to_the_library_without_the_arrays_they_do_not_have
    result = RfqontrolLayer::AcquisitionResult.new(
      label: 'c',
      protocol: :thresholded_iq_integration,
      bin_mode: :append,
      repetitions: 2,
      kind: :thresholded,
      values: [0, 1]
    )

    outputs = RfqontrolLayer.compute_outputs('output bit c; qubit q; c = measure q;', nil, [result], 2)

    output = RfqontrolLayer.outputs_get(outputs, 0)
    assert_equal ['c', [false, true]], [output.name, output.bools]
  end

  def test_arrays_that_share_a_length_must_be_as_long_as_each_other
    result = RfqontrolLayer::AcquisitionResult.new(values: [0, 1], imaginary: [1, 2, 3])

    error = assert_raises(ArgumentError) { RfqontrolLayer.compute_outputs(TwoQubits::ONE, nil, [result], 2) }

    assert_includes error.message, 'differ in length'
  end

  def test_memory_does_not_grow_with_what_is_made_and_let_go_of
    make_many
    before = get_memory

    make_many

    assert_operator get_memory - before, :<, 30_000
  end

  private

  # Reads a device over and over, which leaves memory behind each time it is not freed.
  def make_many
    text = TwoQubits::DEVICE.to_json
    3000.times do |index|
      RfqontrolLayer.device_config_read(text, :json)
      GC.start if (index % 100).zero?
    end
  end

  # The memory of this process, in kB.
  def get_memory = Integer(`ps -o rss= -p #{Process.pid}`)
end
