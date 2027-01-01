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
// A program that does not name the types of `using` gets them with the package.
/// <reference lib="esnext.disposable" preserve="true" />

/** Qblox SPI racks: currents on S4g modules and voltages on D5a modules. */

import type {
  QraceControlRampControl,
  QraceControlSpan,
  QraceControlSpiModuleType,
  QraceControlSpiRack,
} from '../generated/qrace_control/index.js';
import {
  checkHandle,
  checkOptions,
  checkText,
  findNumber,
  refuse,
  toRefusal,
} from './arguments.js';
import { toMilliseconds } from './cluster.js';
import { ControlError } from './errors.js';
import { native } from './native.js';

const CLOSED = 'the rack is closed';
/** The names the options of `SpiRack.connect` have. */
const OPTION_NAMES = ['timeout'];
const RAMP_NAMES = ['rate', 'maxStep'];
const DEFAULT_TIMEOUT = 1;
/** The kind of a module, at the number the C ABI has for it. */
const MODULE_TYPES = ['S4g', 'D5a'] as const;
/** The range of a DAC, at the number the C ABI has for it. */
const SPANS = [
  'range_max_uni',
  'range_max_bi',
  'range_min_bi',
  'range_4V_uni',
  'range_4V_bi',
  'range_8V_uni',
  'range_8V_bi',
  'range_2V_bi',
] as const;

/** The kind of a module in an SPI rack: four current sources, or sixteen voltage sources. */
export type SpiModuleType = (typeof MODULE_TYPES)[number];

/**
 * The range of a DAC. Of an S4g: 0 to 50 mA, -50 to 50 mA and -25 to 25 mA. Of a D5a: 0 to 4 V,
 * -4 to 4 V, 0 to 8 V, -8 to 8 V and -2 to 2 V.
 */
export type Span = (typeof SPANS)[number];

/** How a DAC ramps: in steps of at most `maxStep` amperes or volts, `rate` of them a second. */
export interface Ramp {
  readonly rate: number;
  readonly maxStep: number;
}

/**
 * A connection to a Qblox SPI rack. Its calls are done one after the other, in the order they
 * are made. It is closed by `close`, or at the end of the block it is declared in with `using`.
 */
export class SpiRack implements Disposable {
  readonly #handle: QraceControlSpiRack;
  readonly #rampControl: QraceControlRampControl;
  /** How many calls have not ended yet. */
  #callCount = 0;

  private constructor(handle: QraceControlSpiRack, rampControl: QraceControlRampControl) {
    this.#handle = checkHandle(handle, native.QraceControlSpiRack, 'SpiRack', 'SpiRack.connect');
    this.#rampControl = rampControl;
  }

  /**
   * Opens the serial port of the rack's controller, such as `'/dev/ttyACM0'`, and unlocks it. A
   * port that starts with `socket://` is the TCP socket of an emulated rack. The `timeout` is how
   * long the rack has to answer anything, in seconds: 1 if left out.
   */
  static async connect(port: string, options: { timeout?: number } = {}): Promise<SpiRack> {
    checkText(port, 'port');
    checkOptions(options, 'options', OPTION_NAMES);
    const milliseconds = toMilliseconds(options.timeout ?? DEFAULT_TIMEOUT);
    const handle = await native.spiRackConnect(port, milliseconds);
    return new SpiRack(handle, await native.spiRackGetRampControl(handle));
  }

  /** The version of the firmware of the controller, such as `'v1.6'`. */
  async getFirmwareVersion(): Promise<string> {
    return (await this.#call((rack) => native.spiRackGetFirmwareVersion(rack)))!;
  }

  /** The temperature of the controller, in degrees Celsius. */
  getTemperature(): Promise<number> {
    return this.#call((rack) => native.spiRackGetTemperature(rack));
  }

  /** The positive and the negative battery voltage, in volts. */
  getBatteryVoltages(): Promise<{ positive: number; negative: number }> {
    return this.#call((rack) => native.spiRackGetBatteryVoltages(rack));
  }

  /**
   * Says what module is at an address, 1 to 15. Its DACs are read and not changed. A rack cannot
   * tell an S4g from a D5a: check the type against the module.
   */
  async addSpiModule(address: number, moduleType: SpiModuleType): Promise<void> {
    const type = findNumber<QraceControlSpiModuleType>(MODULE_TYPES, moduleType, 'the type of a module');
    return this.#call((rack) => native.spiRackAddSpiModule(rack, address, type));
  }

  /** The modules that were added, by address. */
  async getModules(): Promise<Map<number, SpiModuleType>> {
    const { modules } = await this.#call((rack) => native.spiRackGetModules(rack));
    return new Map(modules.map((module) => [module.address, MODULE_TYPES[module.moduleType]]));
  }

  /**
   * Sets the current of a DAC of an S4g, in amperes, within its span. It is done when the DAC has
   * read it back, after its ramp if it has one. A ramp that `stopRamp` stops is an
   * `ControlError` of the kind `'stopped'`, and the DAC stays at the step it is on.
   */
  setCurrent(module: number, dac: number, current: number): Promise<void> {
    return this.#call((rack) => native.spiRackSetCurrent(rack, module, dac, current));
  }

  /** Reads the current a DAC of an S4g outputs, in amperes. */
  getCurrent(module: number, dac: number): Promise<number> {
    return this.#call((rack) => native.spiRackGetCurrent(rack, module, dac));
  }

  /**
   * Adds the couplers of an SPI configuration, the text of an `spi_config.toml`, to set the current of
   * each by its name: the S4g that each is on, and the ramp of its DAC.
   */
  addCouplers(spiConfig: string): Promise<void> {
    return this.#call((rack) => native.spiRackAddCouplers(rack, spiConfig));
  }

  /** Sets the current that biases a coupler, in amperes, within its `max_current`, as `setCurrent` does. */
  setCouplerCurrent(coupler: string, current: number): Promise<void> {
    return this.#call((rack) => native.spiRackSetCouplerCurrent(rack, coupler, current));
  }

  /** Reads the current that biases a coupler, in amperes. */
  getCouplerCurrent(coupler: string): Promise<number> {
    return this.#call((rack) => native.spiRackGetCouplerCurrent(rack, coupler));
  }

  /** Sets the voltage of a DAC of a D5a, in volts, within its span, as `setCurrent` a current. */
  setVoltage(module: number, dac: number, voltage: number): Promise<void> {
    return this.#call((rack) => native.spiRackSetVoltage(rack, module, dac, voltage));
  }

  /** Reads the voltage a DAC of a D5a outputs, in volts. */
  getVoltage(module: number, dac: number): Promise<number> {
    return this.#call((rack) => native.spiRackGetVoltage(rack, module, dac));
  }

  /** Changes the span of a DAC, keeping what it outputs. */
  async setSpan(module: number, dac: number, span: Span): Promise<void> {
    const number = findNumber<QraceControlSpan>(SPANS, span, 'a span');
    return this.#call((rack) => native.spiRackSetSpan(rack, module, dac, number));
  }

  /** The span of a DAC: the range of what it outputs. */
  async getSpan(module: number, dac: number): Promise<Span> {
    return SPANS[await this.#call((rack) => native.spiRackGetSpan(rack, module, dac))];
  }

  /** The smallest change a DAC makes in its span, in amperes or volts. */
  getStepsize(module: number, dac: number): Promise<number> {
    return this.#call((rack) => native.spiRackGetStepsize(rack, module, dac));
  }

  /** Makes a DAC go to each new value by a ramp. */
  async setRamp(module: number, dac: number, ramp: Ramp): Promise<void> {
    checkOptions(ramp, 'ramp', RAMP_NAMES);
    const { rate, maxStep } = ramp;
    return this.#call((rack) => native.spiRackSetRamp(rack, module, dac, rate, maxStep));
  }

  /** Makes a DAC go to each new value at once, which is how it starts. */
  clearRamp(module: number, dac: number): Promise<void> {
    return this.#call((rack) => native.spiRackClearRamp(rack, module, dac));
  }

  /** The ramp of a DAC, or `undefined` if it has none. */
  async getRamp(module: number, dac: number): Promise<Ramp | undefined> {
    const ramp = await this.#call((rack) => native.spiRackGetRamp(rack, module, dac));
    return ramp.rate === 0 ? undefined : ramp;
  }

  /** Sets every DAC of every module that was added to 0, each by its ramp if it has one. */
  setDacsZero(): Promise<void> {
    return this.#call((rack) => native.spiRackSetDacsZero(rack));
  }

  /** Stops the ramp that is under way, if one is. It does not wait for the calls before it. */
  stopRamp(): void {
    if (!this.#rampControl.isClosed) {
      native.rampControlStop(this.#rampControl);
    }
  }

  /** Whether a call that ramps is under way. It does not wait for the calls before it. */
  isRamping(): boolean {
    return !this.#rampControl.isClosed && native.rampControlIsRamping(this.#rampControl);
  }

  /**
   * Closes the port, once the call that is under way has ended: its ramp goes on, and is still
   * stopped by `stopRamp`. What the rack outputs stays as it is. Closing it twice does nothing.
   */
  close(): void {
    this.#handle.close();
    this.#closeRampControlIfDone();
  }

  [Symbol.dispose](): void {
    this.close();
  }

  /** Makes a call on the rack, which is refused once the rack is closed. */
  async #call<T>(call: (rack: QraceControlSpiRack) => Promise<T>): Promise<T> {
    if (this.#handle.isClosed) {
      throw refuse(CLOSED);
    }
    this.#callCount += 1;
    try {
      return await call(this.#handle);
    } catch (error) {
      // The layer refuses a call that waited for another while the rack was closed.
      const isRefusedByLayer = !(error instanceof ControlError);
      throw this.#handle.isClosed && isRefusedByLayer ? refuse(CLOSED) : toRefusal(error);
    } finally {
      this.#callCount -= 1;
      this.#closeRampControlIfDone();
    }
  }

  /**
   * Closes the control of a closed rack that no call is using. The control keeps the port open
   * for as long as it is there, and a ramp is seen and stopped through it only.
   */
  #closeRampControlIfDone(): void {
    if (this.#handle.isClosed && this.#callCount === 0) {
      this.#rampControl.close();
    }
  }
}
