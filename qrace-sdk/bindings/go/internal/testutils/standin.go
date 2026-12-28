// This code is part of alqontrol.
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
//

package testutils

import (
	"bufio"
	"cmp"
	"io"
	"os"
	"os/exec"
	"strings"
)

// StandInToken is the token that the stand-in asks for.
const StandInToken = "app-token"

// StandInClientKey is the private key of lab, a client that the stand-in knows, for a test in bindings/go.
const StandInClientKey = "../../crates/remote/stand-in/client_key.pem"

// StandIn is a running server that stands in for one with quantum computers, which crates/remote/stand-in describes.
type StandIn struct {
	URL   string
	input io.Closer
}

// StartStandIn starts the server, for a test in bindings/go. It runs for as long as its StandIn is referred to.
func StartStandIn() (*StandIn, error) {
	command := exec.Command("cargo", "run", "--quiet", "--release", "--locked", "--package", "alqontrol-stand-in")
	command.Dir = "../.."
	command.Stderr = os.Stderr
	input, err := command.StdinPipe()
	if err != nil {
		return nil, err
	}
	output, err := command.StdoutPipe()
	if err != nil {
		return nil, err
	}
	if err := command.Start(); err != nil {
		return nil, err
	}
	url, err := bufio.NewReader(output).ReadString('\n')
	if err != nil {
		return nil, cmp.Or(input.Close(), command.Wait(), err)
	}
	return &StandIn{URL: strings.TrimSpace(url), input: input}, nil
}
