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

// Package testutils holds what the tests of this module share.
package testutils

import (
	"bufio"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"testing"
)

// EmulatorVariable names a path to the qrace-instruments-emulator binary, overriding the default of
// target/release in this repository.
const EmulatorVariable = "QRACE_INSTRUMENTS_EMULATOR"

const listeningPrefix = "Emulated Qblox cluster listening on "

const serialPortPrefix = "Emulated SPI rack on serial port "

const socketPrefix = "Emulated SPI rack on "

// StartQbloxEmulator runs an emulated cluster until the test ends, and returns its address.
// Extra arguments go to "qrace-instruments-emulator qblox".
func StartQbloxEmulator(t *testing.T, arguments ...string) string {
	t.Helper()
	arguments = append([]string{"qblox", "--port", "0"}, arguments...)
	return startEmulator(t, listeningPrefix, arguments)
}

// StartSpiRackEmulator runs an emulated SPI rack until the test ends, and returns its port:
// a serial port that is a pseudo-terminal, or on Windows, which has none, a socket. Extra
// arguments go to "qrace-instruments-emulator spirack".
func StartSpiRackEmulator(t *testing.T, arguments ...string) string {
	t.Helper()
	if runtime.GOOS == "windows" {
		return StartSpiRackEmulatorOnSocket(t, arguments...)
	}
	return startEmulator(t, serialPortPrefix, append([]string{"spirack"}, arguments...))
}

// StartSpiRackEmulatorOnSocket runs an emulated SPI rack on a local TCP port until the test
// ends, and returns its port, "socket://127.0.0.1:<port>".
func StartSpiRackEmulatorOnSocket(t *testing.T, arguments ...string) string {
	t.Helper()
	arguments = append([]string{"spirack", "--tcp-port", "0"}, arguments...)
	return startEmulator(t, socketPrefix, arguments)
}

// startEmulator runs the emulator until the test ends, and returns what follows prefix in
// the line it prints first.
func startEmulator(t *testing.T, prefix string, arguments []string) string {
	t.Helper()
	command := exec.Command(emulatorPath(), arguments...)
	output, err := command.StdoutPipe()
	if err != nil {
		t.Fatalf("could not read the emulator's output: %v", err)
	}
	if err := command.Start(); err != nil {
		t.Fatalf("could not start the emulator (build it with `cargo build --release -p qrace-twin --bin qrace-instruments-emulator`): %v", err)
	}
	t.Cleanup(func() {
		_ = command.Process.Kill()
		_ = command.Wait()
	})

	line, err := bufio.NewReader(output).ReadString('\n')
	if err != nil || !strings.HasPrefix(line, prefix) {
		t.Fatalf("the emulator did not say where it is: %q, %v", line, err)
	}
	return strings.TrimSpace(strings.TrimPrefix(line, prefix))
}

func emulatorPath() string {
	if path := os.Getenv(EmulatorVariable); path != "" {
		return path
	}
	_, thisFile, _, _ := runtime.Caller(0)
	repository := filepath.Join(filepath.Dir(thisFile), "..", "..", "..", "..")
	return filepath.Join(repository, "target", "release", "qrace-instruments-emulator")
}
