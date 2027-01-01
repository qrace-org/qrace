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

require 'monitor'

module Qrace::Control
  # How a DAC goes to a new value: in steps of at most `max_step`, at `rate` a second, in amperes or volts.
  Ramp = Data.define(:rate, :max_step)

  # A Qblox SPI rack: currents on its S4g modules and voltages on its D5a modules.
  #
  # Several threads may use one. A call that ramps returns when the ramp is done; `stop_ramp` from another thread
  # stops it, as does an Interrupt, such as Ctrl-C.
  class SpiRack
    # How long the rack has to answer, in seconds, if it is not told.
    DEFAULT_TIMEOUT = 1
    # The spans of a DAC, by the library's names of them: `:range_max_bi` is its `:span_max_bi`.
    SPANS = QraceControlLayer::SPAN.keys.to_h { |span| [span.to_s.sub('span', 'range').to_sym, span] }.freeze
    private_constant :SPANS

    # Opens the serial port of the rack's controller, such as `/dev/ttyACM0`, or `socket://127.0.0.1:5026` for an
    # emulated rack. With a block, gives it the rack, closes that at the end, and returns what the block does.
    def self.connect(port, timeout: DEFAULT_TIMEOUT)
      rack = new(QraceControlLayer.spi_rack_connect(port, Cluster.get_milliseconds(timeout)))
      return rack unless block_given?

      begin
        yield rack
      ensure
        rack.close
      end
    end

    private_class_method :new

    def initialize(handle) # :nodoc:
      @handle = handle
      @control = QraceControlLayer.spi_rack_get_ramp_control(handle)
      @turn = Monitor.new
    end

    def get_firmware_version = in_turn { QraceControlLayer.spi_rack_get_firmware_version(@handle) }

    # The temperature of the controller, in degrees Celsius.
    def get_temperature = in_turn { QraceControlLayer.spi_rack_get_temperature(@handle) }

    # The positive and the negative battery voltage, in volts.
    def get_battery_voltages
      in_turn { QraceControlLayer.spi_rack_get_battery_voltages(@handle) }.values_at(:positive, :negative)
    end

    # Says that the module at an address, 1 to 15, is an `:s4g` or a `:d5a`.
    def add_spi_module(address, module_type)
      in_turn { QraceControlLayer.spi_rack_add_spi_module(@handle, address, module_type) }
    end

    # Gives the type of each module that was added, by its address.
    def get_modules
      found = in_turn { QraceControlLayer.spi_rack_get_modules(@handle) }
      found.modules.to_h { |item| [item.address, item.module_type] }
    end

    # Sets the current, in amperes, of a DAC of an S4g.
    def set_current(module_address, dac, current)
      ramping { QraceControlLayer.spi_rack_set_current(@handle, module_address, dac, current) }
    end

    def get_current(module_address, dac)
      in_turn { QraceControlLayer.spi_rack_get_current(@handle, module_address, dac) }
    end

    # Adds the couplers of an SPI configuration, the text of an `spi_config.toml`, to set the current of
    # each by its name: the S4g that each is on, and the ramp of its DAC.
    def add_couplers(spi_config)
      in_turn { QraceControlLayer.spi_rack_add_couplers(@handle, spi_config) }
    end

    # Sets the current, in amperes, that biases a coupler, within its `max_current`.
    def set_coupler_current(coupler, current)
      ramping { QraceControlLayer.spi_rack_set_coupler_current(@handle, coupler, current) }
    end

    def get_coupler_current(coupler)
      in_turn { QraceControlLayer.spi_rack_get_coupler_current(@handle, coupler) }
    end

    # Sets the voltage, in volts, of a DAC of a D5a.
    def set_voltage(module_address, dac, voltage)
      ramping { QraceControlLayer.spi_rack_set_voltage(@handle, module_address, dac, voltage) }
    end

    def get_voltage(module_address, dac)
      in_turn { QraceControlLayer.spi_rack_get_voltage(@handle, module_address, dac) }
    end

    # Changes the span of a DAC, such as `:range_max_bi` or `:range_4v_bi`, keeping what it outputs.
    def set_span(module_address, dac, span)
      native = QraceControlLayer.get_number(SPANS, span, 'span')
      in_turn { QraceControlLayer.spi_rack_set_span(@handle, module_address, dac, native) }
    end

    def get_span(module_address, dac)
      SPANS.key(in_turn { QraceControlLayer.spi_rack_get_span(@handle, module_address, dac) })
    end

    # The smallest change a DAC makes in its span.
    def get_stepsize(module_address, dac)
      in_turn { QraceControlLayer.spi_rack_get_stepsize(@handle, module_address, dac) }
    end

    # Makes a DAC go to each new value by a Ramp.
    def set_ramp(module_address, dac, ramp)
      in_turn { QraceControlLayer.spi_rack_set_ramp(@handle, module_address, dac, ramp.rate, ramp.max_step) }
    end

    # Makes a DAC go to each new value at once.
    def clear_ramp(module_address, dac)
      in_turn { QraceControlLayer.spi_rack_clear_ramp(@handle, module_address, dac) }
    end

    # Gives the Ramp of a DAC, or nil if it has none.
    def get_ramp(module_address, dac)
      ramp = in_turn { QraceControlLayer.spi_rack_get_ramp(@handle, module_address, dac) }
      Ramp.new(**ramp) unless ramp[:rate].zero?
    end

    # Sets every DAC of every module to 0, each by its ramp if it has one.
    def set_dacs_zero
      ramping { QraceControlLayer.spi_rack_set_dacs_zero(@handle) }
    end

    # Stops the ramp that is under way, if one is: its DAC stays where it is, and the call that ramps is an Error of
    # the kind `:stopped`.
    def stop_ramp = QraceControlLayer.ramp_control_stop(@control)

    def ramping? = QraceControlLayer.ramp_control_is_ramping(@control)

    # Closes the connection, once the calls of other threads are done. What the rack outputs stays.
    def close
      in_turn { @handle.close }
    end

    private

    # Does a call with none of another thread beside it. An Interrupt while it waits stops the ramp it waits for.
    def in_turn(&)
      @turn.synchronize(&)
    rescue Interrupt
      stop_ramp
      raise
    end

    # Does a call that ramps, which an Interrupt stops.
    def ramping(&)
      in_turn { StoppableCall.wait_for(method(:stop_ramp), &) }
    end
  end
end
