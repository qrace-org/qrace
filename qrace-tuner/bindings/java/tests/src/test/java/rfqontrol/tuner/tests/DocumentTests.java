// This code is part of rfqontrol-tuner.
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

package rfqontrol.tuner.tests;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.NoSuchFileException;
import java.nio.file.Path;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import rfqontrol.tuner.DeviceConfig;
import rfqontrol.tuner.ErrorKind;
import rfqontrol.tuner.HardwareConfig;
import rfqontrol.tuner.NodeConfig;
import rfqontrol.tuner.RfqontrolTunerException;
import rfqontrol.tuner.SpiConfig;

class DocumentTests {
    @Test
    void each_configuration_reads_its_file_and_what_it_writes() throws IOException {
        try (var device = DeviceConfig.fromFile(Path.of("device_config.toml"));
                var node = NodeConfig.fromFile(Path.of("node_config.toml"));
                var hardware = HardwareConfig.fromFile(Path.of("hardware.json"));
                var spi = SpiConfig.fromFile(Path.of("spi_config.toml"));
                var deviceAgain = DeviceConfig.fromJson(device.toJson());
                var nodeAgain = NodeConfig.fromJson(node.toJson());
                var hardwareAgain = HardwareConfig.fromJson(hardware.toJson());
                var spiAgain = SpiConfig.fromJson(spi.toJson())) {
            assertEquals(device.toJson(), deviceAgain.toJson());
            assertEquals(node.toJson(), nodeAgain.toJson());
            assertEquals(hardware.toJson(), hardwareAgain.toJson());
            assertEquals(spi.toJson(), spiAgain.toJson());
        }
    }

    @Test
    void a_configuration_with_a_mistake_is_refused_saying_what_it_is() {
        var error = assertThrows(
            RfqontrolTunerException.class, () -> DeviceConfig.fromToml("[device]\nnme = 'chip'"));

        assertEquals(ErrorKind.INVALID_INPUT, error.getKind());
        assertTrue(error.getMessage().contains("nme"), error.getMessage());
    }

    @Test
    void a_file_that_is_missing_or_whose_name_says_no_format_is_refused() {
        assertThrows(NoSuchFileException.class, () -> DeviceConfig.fromFile(Path.of("missing.toml")));
        assertThrows(IllegalArgumentException.class, () -> DeviceConfig.fromFile(Path.of("missing.txt")));
    }

    @Test
    void a_file_may_start_with_a_byte_order_mark(@TempDir Path folder) throws IOException {
        Path file = folder.resolve("spi_config.toml");
        Files.writeString(file, "\uFEFF" + Files.readString(Path.of("spi_config.toml")));

        try (var marked = SpiConfig.fromFile(file); var spi = SpiConfig.fromFile(Path.of("spi_config.toml"))) {
            assertEquals(spi.toJson(), marked.toJson());
        }
    }

    @Test
    void a_text_that_cannot_be_used_is_refused_by_its_name() {
        var missing = assertThrows(NullPointerException.class, () -> DeviceConfig.fromToml(null));
        var cut = assertThrows(IllegalArgumentException.class, () -> DeviceConfig.fromToml("[device]\0"));

        assertEquals("text", missing.getMessage());
        assertTrue(cut.getMessage().startsWith("text "), cut.getMessage());
    }
}
