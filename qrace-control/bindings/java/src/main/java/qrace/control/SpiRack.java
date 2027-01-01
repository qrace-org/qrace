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

package qrace.control;

import java.time.Duration;
import java.util.Collections;
import java.util.Map;
import java.util.Objects;
import java.util.TreeMap;
import java.util.function.Consumer;
import java.util.function.Function;
import qrace.control.QraceControlLayer.QraceControlApi;
import qrace.control.QraceControlLayer.QraceControlApi.SpiRackGetBatteryVoltagesResult;
import qrace.control.QraceControlLayer.QraceControlApi.SpiRackGetRampResult;
import qrace.control.QraceControlLayer.QraceControlRampControl;
import qrace.control.QraceControlLayer.QraceControlSpan;
import qrace.control.QraceControlLayer.QraceControlSpiModule;
import qrace.control.QraceControlLayer.QraceControlSpiModuleType;
import qrace.control.QraceControlLayer.QraceControlSpiRack;

/**
 * A connection to a Qblox SPI rack: currents on S4g modules and voltages on D5a modules. {@link #close}
 * closes it.
 *
 * <p>Every call waits for the rack, a ramp to its end, and a call from another thread waits for the one
 * before it. Only {@link #stopRamp}, {@link #isRamping} and {@link #close} do not wait.
 */
public final class SpiRack implements AutoCloseable {
    static {
        NativeLibrary.QRACE_CONTROL.load();
    }

    private static final Duration DEFAULT_TIMEOUT = Duration.ofSeconds(1);

    private final QraceControlSpiRack handle;
    private final QraceControlRampControl rampControl;

    private SpiRack(QraceControlSpiRack handle) {
        this.handle = handle;
        rampControl = QraceControlApi.spiRackGetRampControl(handle);
    }

    /**
     * How a DAC ramps: in steps of at most {@code maxStep} amperes or volts, {@code rate} of them a second.
     *
     * @param rate How many amperes or volts it changes by in a second.
     * @param maxStep The most it changes by at once.
     */
    public record Ramp(double rate, double maxStep) {
    }

    /**
     * The battery voltages of a rack, in volts.
     *
     * @param positive That of the positive battery.
     * @param negative That of the negative battery.
     */
    public record BatteryVoltages(double positive, double negative) {
    }

    /** Connects to a rack that has a second to answer anything. */
    public static SpiRack connect(String port) {
        return connect(port, DEFAULT_TIMEOUT);
    }

    /**
     * Opens the serial port of the rack's controller, such as {@code /dev/ttyACM0}, and unlocks it. A port
     * that starts with {@code socket://} is the TCP socket of an emulated rack. The timeout is how long the
     * rack has to answer anything.
     */
    public static SpiRack connect(String port, Duration timeout) {
        Arguments.checkText(port, "port");
        Objects.requireNonNull(timeout, "timeout");
        return new SpiRack(QraceControlApi.spiRackConnect(port, Arguments.checkTimeout(timeout)));
    }

    /** The version of the firmware of the controller, such as {@code v1.6}. */
    public String getFirmwareVersion() {
        return call(QraceControlApi::spiRackGetFirmwareVersion);
    }

    /** The temperature of the controller, in degrees Celsius. */
    public double getTemperature() {
        return call(QraceControlApi::spiRackGetTemperature);
    }

    /** The positive and the negative battery voltage. */
    public BatteryVoltages getBatteryVoltages() {
        SpiRackGetBatteryVoltagesResult voltages = call(QraceControlApi::spiRackGetBatteryVoltages);
        return new BatteryVoltages(voltages.positive(), voltages.negative());
    }

    /**
     * Says what module is at an address, 1 to 15. Its DACs are read and not changed. A rack cannot tell an
     * S4g from a D5a: check the type against the module.
     */
    public void addSpiModule(int address, SpiModuleType moduleType) {
        QraceControlSpiModuleType type = QraceControlSpiModuleType.valueOf(Objects.requireNonNull(moduleType, "moduleType").name());
        run(rack -> QraceControlApi.spiRackAddSpiModule(rack, address, type));
    }

    /** The modules that were added, by address. */
    public Map<Integer, SpiModuleType> getModules() {
        Map<Integer, SpiModuleType> modules = new TreeMap<>();
        for (QraceControlSpiModule module : call(QraceControlApi::spiRackGetModules).modules()) {
            modules.put(module.address(), SpiModuleType.valueOf(module.moduleType().name()));
        }
        return Collections.unmodifiableMap(modules);
    }

    /**
     * Sets the current of a DAC of an S4g, in amperes, within its span. It is done when the DAC has read it
     * back, after its ramp if it has one. A ramp that {@link #stopRamp} stops is an {@link ControlException}
     * of the kind {@link ErrorKind#STOPPED}, and the DAC stays at the step it is on.
     */
    public void setCurrent(int module, int dac, double current) {
        run(rack -> QraceControlApi.spiRackSetCurrent(rack, module, dac, current));
    }

    /** Reads the current a DAC of an S4g outputs, in amperes. */
    public double getCurrent(int module, int dac) {
        return call(rack -> QraceControlApi.spiRackGetCurrent(rack, module, dac));
    }

    /**
     * Adds the couplers of an SPI configuration, the text of an {@code spi_config.toml}, to set the current
     * of each by its name: the S4g that each is on, and the ramp of its DAC.
     */
    public void addCouplers(String spiConfig) {
        run(rack -> QraceControlApi.spiRackAddCouplers(rack, spiConfig));
    }

    /**
     * Sets the current that biases a coupler, in amperes, within its {@code max_current}, as
     * {@link #setCurrent} does.
     */
    public void setCouplerCurrent(String coupler, double current) {
        run(rack -> QraceControlApi.spiRackSetCouplerCurrent(rack, coupler, current));
    }

    /** Reads the current that biases a coupler, in amperes. */
    public double getCouplerCurrent(String coupler) {
        return call(rack -> QraceControlApi.spiRackGetCouplerCurrent(rack, coupler));
    }

    /** Sets the voltage of a DAC of a D5a, in volts, within its span, as {@link #setCurrent} a current. */
    public void setVoltage(int module, int dac, double voltage) {
        run(rack -> QraceControlApi.spiRackSetVoltage(rack, module, dac, voltage));
    }

    /** Reads the voltage a DAC of a D5a outputs, in volts. */
    public double getVoltage(int module, int dac) {
        return call(rack -> QraceControlApi.spiRackGetVoltage(rack, module, dac));
    }

    /** Changes the span of a DAC, keeping what it outputs. */
    public void setSpan(int module, int dac, Span span) {
        QraceControlSpan layerSpan = QraceControlSpan.of(Objects.requireNonNull(span, "span").ordinal());
        run(rack -> QraceControlApi.spiRackSetSpan(rack, module, dac, layerSpan));
    }

    /** Reads the span of a DAC. */
    public Span getSpan(int module, int dac) {
        return Span.values()[call(rack -> QraceControlApi.spiRackGetSpan(rack, module, dac)).value];
    }

    /** The smallest change a DAC makes in its span, in amperes or volts. */
    public double getStepsize(int module, int dac) {
        return call(rack -> QraceControlApi.spiRackGetStepsize(rack, module, dac));
    }

    /** Makes a DAC go to each new value by a ramp. */
    public void setRamp(int module, int dac, Ramp ramp) {
        Objects.requireNonNull(ramp, "ramp");
        run(rack -> QraceControlApi.spiRackSetRamp(rack, module, dac, ramp.rate(), ramp.maxStep()));
    }

    /** Makes a DAC go to each new value at once, which is how it starts. */
    public void clearRamp(int module, int dac) {
        run(rack -> QraceControlApi.spiRackClearRamp(rack, module, dac));
    }

    /** The ramp of a DAC, or null if it has none. */
    public Ramp getRamp(int module, int dac) {
        SpiRackGetRampResult ramp = call(rack -> QraceControlApi.spiRackGetRamp(rack, module, dac));
        return ramp.rate() == 0 ? null : new Ramp(ramp.rate(), ramp.maxStep());
    }

    /** Sets every DAC of every module that was added to 0, each by its ramp if it has one. */
    public void setDacsZero() {
        run(QraceControlApi::spiRackSetDacsZero);
    }

    /** Stops the ramp that is under way, if one is. */
    public void stopRamp() {
        QraceControlApi.rampControlStop(rampControl);
    }

    /** Whether a call that ramps is under way. */
    public boolean isRamping() {
        return QraceControlApi.rampControlIsRamping(rampControl);
    }

    /**
     * Closes the port, once the call that is under way has ended: its ramp goes on, and is still stopped by
     * {@link #stopRamp}. What the rack outputs stays as it is.
     */
    @Override
    public void close() {
        handle.close();
    }

    /** Makes a call on the rack, in its turn, which is refused once the rack is closed. */
    private synchronized <T> T call(Function<QraceControlSpiRack, T> call) {
        if (handle.isClosed()) {
            throw new IllegalStateException("the rack is closed");
        }
        return call.apply(handle);
    }

    /** The same, of a call that gives nothing. */
    private void run(Consumer<QraceControlSpiRack> call) {
        call(rack -> {
            call.accept(rack);
            return null;
        });
    }
}
