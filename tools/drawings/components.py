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
"""The drawing at the head of each library's pages."""

from drawing import Drawing


def draw_sdk() -> Drawing:
    """Draws what the SDK does with a circuit."""
    drawing = Drawing(
        "sdk",
        "A circuit is built or read from OpenQASM 3. It is drawn, simulated, or fitted to a device and sent to a backend.",
        760,
        300,
    )
    build = drawing.box(20, 40, 180, 60, "Built in code", "h, cx, measure", kind="sdk")
    read = drawing.box(20, 196, 180, 60, "Read from a file", "OpenQASM 3 or 2", kind="sdk")
    circuit = drawing.box(270, 110, 190, 76, "QuantumCircuit", "is an OpenQASM 3", "program, kept whole", kind="sdk")
    draw = drawing.box(540, 20, 200, 56, "Drawn", "text, SVG, LaTeX", kind="sdk")
    simulate = drawing.box(540, 120, 200, 56, "Simulated", "exactly, or with noise", kind="sdk")
    send = drawing.box(540, 220, 200, 56, "Fitted, and sent", "to a backend, as a job", kind="sdk")
    drawing.arrow([build.point("right"), (365, 70), circuit.point("top")])
    drawing.arrow([read.point("right"), (365, 226), circuit.point("bottom")], is_double=True)
    drawing.arrow([circuit.point("right"), simulate.point("left")])
    drawing.arrow([circuit.point("right"), (500, 148), (500, 48), draw.point("left")])
    drawing.arrow([circuit.point("right"), (500, 148), (500, 248), send.point("left")])
    return drawing


def draw_control() -> Drawing:
    """Draws the stages of the control library."""
    drawing = Drawing(
        "control",
        "A program is parsed into a syntax tree, converted to a schedule, compiled to a timed schedule and then to "
        "instructions, which run on a cluster or its twin and give results.",
        760,
        330,
    )
    program = drawing.box(20, 24, 200, 56, "OpenQASM 3", "gates and OpenPulse")
    tree = drawing.box(280, 24, 200, 56, "Syntax tree", "what the program says", kind="control")
    schedule = drawing.box(540, 24, 200, 56, "Schedule", "operations in order", kind="control")
    timed = drawing.box(540, 150, 200, 56, "Timed schedule", "pulses, each with its time", kind="control")
    instructions = drawing.box(280, 150, 200, 56, "Instructions", "Q1ASM and settings", kind="control")
    results = drawing.box(20, 150, 200, 56, "Results", "points or bits", kind="control")
    device = drawing.box(540, 256, 200, 56, "Device configuration", "how a gate becomes pulses")
    hardware = drawing.box(280, 256, 200, 56, "Hardware configuration", "which output is which port")
    drawing.arrow([program.point("right"), tree.point("left")])
    drawing.arrow([tree.point("right"), schedule.point("left")])
    drawing.arrow([schedule.point("bottom"), timed.point("top")], "compile to the device")
    drawing.arrow([timed.point("left"), instructions.point("right")])
    drawing.arrow([instructions.point("left"), results.point("right")])
    drawing.text(250, 136, "run, on a cluster or its twin")
    drawing.arrow([device.point("top"), timed.point("bottom")])
    drawing.arrow([hardware.point("top"), instructions.point("bottom")])
    return drawing


def draw_tuner() -> Drawing:
    """Draws a session of the tuner."""
    drawing = Drawing(
        "tuner",
        "A session orders the nodes, runs each through the control library, and keeps what it finds. It gives the "
        "device's values, a file of calibrated gates and the backend's seed file.",
        760,
        400,
    )
    configs = drawing.box(20, 60, 180, 76, "Configurations", "rough values, sweeps,", "wiring, addresses")
    drawing.group(250, 16, 494, 210, "A session, for each node up to the target")
    program = drawing.box(276, 56, 190, 56, "Program", "OpenQASM 3 with OpenPulse", kind="tuner")
    control = drawing.box(530, 56, 190, 56, "qrace-control", "plays it at each point", kind="control")
    dataset = drawing.box(530, 150, 190, 56, "Dataset", "an axis for each sweep", kind="tuner")
    fits = drawing.box(276, 150, 190, 56, "Fits", "a value and its error", kind="tuner")
    drawing.arrow([configs.point("right"), (276, 98)])
    drawing.arrow([program.point("right"), control.point("left")])
    drawing.arrow([control.point("bottom"), dataset.point("top")])
    drawing.arrow([dataset.point("left"), fits.point("right")])
    drawing.arrow([fits.point("top"), program.point("bottom")])
    state = drawing.box(276, 262, 190, 50, "Device state", "every value found", kind="tuner")
    drawing.arrow([fits.point("bottom"), state.point("top")])
    outcomes = [
        drawing.box(20, 336, 220, 50, "results.json", "to start the next session from"),
        drawing.box(261, 336, 220, 50, "Device file", "calibrated gates, as OpenPulse"),
        drawing.box(502, 336, 238, 50, "Seed file", "what qrace-backend starts from"),
    ]
    drawing.arrow([state.point("left"), (130, 287), outcomes[0].point("top")])
    drawing.arrow([state.point("bottom"), outcomes[1].point("top")])
    drawing.arrow([state.point("right"), (621, 287), outcomes[2].point("top")])
    return drawing


def draw_cloud() -> Drawing:
    """Draws who connects to a cloud, and what it keeps."""
    drawing = Drawing(
        "cloud",
        "People in browsers, their programs and the backends of the chips all connect to the cloud. It keeps people, "
        "projects and jobs in a database, and circuits and results in files.",
        760,
        330,
    )
    browser = drawing.box(20, 30, 190, 56, "A browser", "signed in, by a provider", kind="other")
    program = drawing.box(20, 130, 190, 56, "A program", "with a token", kind="sdk")
    drawing.group(270, 16, 220, 298, "qrace-cloud")
    api = drawing.box(
        290, 52, 180, 134, "The API", "who may do what,", "limits, bookings,", "requests, notices", kind="cloud"
    )
    database = drawing.box(290, 206, 180, 44, "The database", "people, projects, jobs")
    drawing.box(290, 258, 180, 44, "Files", "circuits and results")
    drawing.group(550, 16, 194, 104, "Beside one chip")
    first = drawing.box(566, 48, 162, 56, "qrace-backend", "and its chip", kind="backend")
    drawing.group(550, 134, 194, 104, "Beside another")
    second = drawing.box(566, 166, 162, 56, "qrace-backend", "and its chip", kind="backend")
    drawing.arrow([browser.point("right"), (290, 58)])
    drawing.arrow([program.point("right"), (290, 158)])
    drawing.arrow([first.point("left"), (470, 76)])
    drawing.arrow([second.point("left"), (518, 194), (518, 150), (470, 150)])
    drawing.arrow([api.point("bottom"), database.point("top")], is_double=True)
    drawing.text(647, 272, "Every arrow is a connection,")
    drawing.text(647, 290, "from the one who opens it")
    return drawing
