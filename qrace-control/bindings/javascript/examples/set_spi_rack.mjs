// This code is part of rfqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

// Sets a current or a voltage on an SPI rack and reads it back.
//
//   node examples/set_spi_rack.mjs PORT ADDRESS S4g|D5a DAC VALUE
//
// The arguments are the serial port, the address of the module, its type, the DAC and the value:
// amperes for an S4g, volts for a D5a.

import { SpiRack } from '@placeholder/rfqontrol';

const [port, addressText, moduleType, dacText, valueText] = process.argv.slice(2);
if (process.argv.length !== 7 || !['S4g', 'D5a'].includes(moduleType)) {
  console.error('usage: set_spi_rack.mjs PORT ADDRESS S4g|D5a DAC VALUE');
  process.exit(1);
}
const address = Number(addressText);
const dac = Number(dacText);
const value = Number(valueText);
const isCurrent = moduleType === 'S4g';
const unit = isCurrent ? 'A' : 'V';

const rack = await SpiRack.connect(port);
console.log(`firmware ${await rack.getFirmwareVersion()}, ${await rack.getTemperature()} °C`);
await rack.addSpiModule(address, moduleType);
const [span, stepsize] = [await rack.getSpan(address, dac), await rack.getStepsize(address, dac)];
console.log(`span ${span}, in steps of ${stepsize} ${unit}`);
const read = () => (isCurrent ? rack.getCurrent(address, dac) : rack.getVoltage(address, dac));
const before = await read();
await (isCurrent ? rack.setCurrent(address, dac, value) : rack.setVoltage(address, dac, value));
console.log(`dac ${dac} of module ${address}: ${before} ${unit} -> ${await read()} ${unit}`);
rack.close();
