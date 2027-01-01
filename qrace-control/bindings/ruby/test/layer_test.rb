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

require 'timeout'
require 'utils/two_qubits'

# What the generated layer does that the package does not show.
class LayerTest < Minitest::Test
  # A program that takes a while to read.
  LONG = %(include "stdgates.inc"; qubit q; #{'x q; ' * 100_000}).freeze

  def test_the_library_that_is_loaded_says_the_version_of_its_source
    assert_equal QraceControlLayer::VERSION, QraceControlLayer.get_version
    assert_equal QraceTwinLayer::VERSION, QraceTwinLayer.get_version
  end

  def test_a_handle_that_is_closed_is_refused_and_may_be_closed_again
    options = QraceControlLayer.conversion_options_new
    2.times { options.close }

    assert_raises(IOError) { QraceControlLayer.conversion_options_set_time_step(options, 1e-9) }
  end

  def test_a_handle_of_another_class_or_a_copy_is_refused
    assert_raises(TypeError) { QraceControlLayer.device_config_to_json(TwoQubits::HARDWARE.handle) }
    assert_raises(TypeError) { TwoQubits::DEVICE.handle.dup }
  end

  def test_calls_on_one_handle_are_done_one_after_the_other
    options = QraceControlLayer.conversion_options_new
    done = Thread::Queue.new
    first = hold(options) { done << :first }

    QraceControlLayer.convert_to_schedule(TwoQubits::ONE, options)
    done << :second

    first.join
    assert_equal [:first, :second], Array.new(2) { done.pop }
  end

  def test_a_handle_is_closed_once_the_call_that_uses_it_is_done
    options = QraceControlLayer.conversion_options_new
    done = Thread::Queue.new
    user = hold(options) { done << :used }
    waiter = Thread.new { assert_raises(IOError) { QraceControlLayer.convert_to_schedule(LONG, options) } }
    sleep(0.003)

    options.close
    done << :closed

    [user, waiter].each(&:join)
    assert_equal [:used, :closed], Array.new(2) { done.pop }
  end

  def test_a_call_that_is_interrupted_lets_go_of_its_handles
    options = QraceControlLayer.conversion_options_new

    assert_raises(Timeout::Error) do
      Timeout.timeout(0.001) { QraceControlLayer.convert_to_schedule(LONG, options) }
    end

    # It would wait for ever for a handle that was not let go of.
    options.close
  end

  def test_what_interrupts_a_thread_waits_until_its_call_is_done
    caller = Thread.current
    is_done = false

    assert_raises(Interrupt) do
      QraceControlLayer.call([]) do
        Thread.new { caller.raise(Interrupt) }.join
        is_done = true
      end
    end

    assert is_done
  end

  def test_a_text_is_no_number
    error = assert_raises(TypeError) { QraceControlLayer.operation_idle_pulse('0.5') }

    assert_equal '`duration` must be a number, not String', error.message
  end

  def test_the_modules_of_a_rack_are_read
    TwoQubits.start_twin do |twin|
      rack = QraceControlLayer.spi_rack_connect(twin.rack_addresses.values.first, 1000)
      QraceControlLayer.spi_rack_add_spi_module(rack, 1, :s4g)

      modules = QraceControlLayer.spi_rack_get_modules(rack).modules

      assert_equal [[1, :s4g]], modules.map(&:to_a)
      rack.close
    end
  end

  def test_a_child_process_does_not_free_what_its_parent_has
    finalizer = QraceControlLayer::NativeHandle.make_finalizer(->(_address) { exit!(false) }, 1)

    child = fork { finalizer.call }

    assert_predicate Process.wait2(child).last, :success?
  end

  def test_results_are_given_back_to_the_library_without_the_arrays_they_do_not_have
    result = QraceControlLayer::AcquisitionResult.new(
      label: 'c',
      protocol: :thresholded_iq_integration,
      bin_mode: :append,
      repetitions: 2,
      kind: :thresholded,
      values: [0, 1]
    )

    outputs = QraceControlLayer.compute_outputs('output bit c; qubit q; c = measure q;', nil, [result], 2)

    output = QraceControlLayer.outputs_get(outputs, 0)
    assert_equal ['c', [false, true]], [output.name, output.bools]
  end

  def test_arrays_that_share_a_length_must_be_as_long_as_each_other
    result = QraceControlLayer::AcquisitionResult.new(values: [0, 1], imaginary: [1, 2, 3])

    error = assert_raises(ArgumentError) { QraceControlLayer.compute_outputs(TwoQubits::ONE, nil, [result], 2) }

    assert_includes error.message, 'differ in length'
  end

  def test_memory_does_not_grow_with_what_is_made_and_let_go_of
    make_many
    before = get_memory

    make_many

    assert_operator get_memory - before, :<, 30_000
  end

  private

  # Starts a call on another thread that uses the handle for a while, and does the block before it lets go of it. Returns
  # the thread once the handle is taken.
  def hold(handle)
    taken = Thread::Queue.new
    thread = Thread.new do
      QraceControlLayer.call([handle]) do
        taken << true
        sleep(0.05)
        yield
      end
    end
    taken.pop
    thread
  end

  # Reads a device over and over, which leaves memory behind each time it is not freed.
  def make_many
    text = TwoQubits::DEVICE.to_json
    3000.times do |index|
      QraceControlLayer.device_config_read(text, :json)
      GC.start if (index % 100).zero?
    end
  end

  # The memory of this process, in kB.
  def get_memory = Integer(`ps -o rss= -p #{Process.pid}`)
end
