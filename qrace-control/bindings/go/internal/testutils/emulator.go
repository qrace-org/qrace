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

// EmulatorVariable names a path to the rfqontrol-emulator binary, overriding the default of
// target/release in this repository.
const EmulatorVariable = "RFQONTROL_EMULATOR"

const listeningPrefix = "Emulated Qblox cluster listening on "

// StartQbloxEmulator runs an emulated cluster until the test ends, and returns its address.
// Extra arguments go to "rfqontrol-emulator qblox".
func StartQbloxEmulator(t *testing.T, arguments ...string) string {
	t.Helper()
	arguments = append([]string{"qblox", "--port", "0"}, arguments...)
	command := exec.Command(emulatorPath(), arguments...)
	output, err := command.StdoutPipe()
	if err != nil {
		t.Fatalf("could not read the emulator's output: %v", err)
	}
	if err := command.Start(); err != nil {
		t.Fatalf("could not start the emulator (build it with `cargo build --release -p rfqontrol-emulator`): %v", err)
	}
	t.Cleanup(func() {
		_ = command.Process.Kill()
		_ = command.Wait()
	})

	line, err := bufio.NewReader(output).ReadString('\n')
	if err != nil || !strings.HasPrefix(line, listeningPrefix) {
		t.Fatalf("the emulator did not say where it listens: %q, %v", line, err)
	}
	return strings.TrimSpace(strings.TrimPrefix(line, listeningPrefix))
}

func emulatorPath() string {
	if path := os.Getenv(EmulatorVariable); path != "" {
		return path
	}
	_, thisFile, _, _ := runtime.Caller(0)
	repository := filepath.Join(filepath.Dir(thisFile), "..", "..", "..", "..")
	return filepath.Join(repository, "target", "release", "rfqontrol-emulator")
}
