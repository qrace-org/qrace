// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

import qrace.control.SpiModuleType;
import qrace.control.SpiRack;

/**
 * Sets a current or a voltage on an SPI rack and reads it back.
 *
 * <p>The arguments are PORT ADDRESS S4G|D5A DAC VALUE: the serial port, the address of the module, its type,
 * the DAC and the value, amperes for an S4g and volts for a D5a.
 */
public class SetSpiRack {
    public static void main(String[] args) {
        if (args.length != 5) {
            System.err.println("usage: SetSpiRack PORT ADDRESS S4G|D5A DAC VALUE");
            System.exit(1);
        }
        int address = Integer.parseInt(args[1]);
        SpiModuleType type = SpiModuleType.valueOf(args[2]);
        int dac = Integer.parseInt(args[3]);
        double value = Double.parseDouble(args[4]);
        boolean isCurrent = type == SpiModuleType.S4G;
        String unit = isCurrent ? " A" : " V";

        try (var rack = SpiRack.connect(args[0])) {
            System.out.println("firmware " + rack.getFirmwareVersion() + ", " + rack.getTemperature() + " °C");
            rack.addSpiModule(address, type);
            System.out.println(
                "span " + rack.getSpan(address, dac) + ", in steps of " + rack.getStepsize(address, dac) + unit);
            double before = isCurrent ? rack.getCurrent(address, dac) : rack.getVoltage(address, dac);
            if (isCurrent) {
                rack.setCurrent(address, dac, value);
            } else {
                rack.setVoltage(address, dac, value);
            }
            double after = isCurrent ? rack.getCurrent(address, dac) : rack.getVoltage(address, dac);
            System.out.println("dac " + dac + " of module " + address + ": " + before + unit + " -> " + after + unit);
        }
    }
}
