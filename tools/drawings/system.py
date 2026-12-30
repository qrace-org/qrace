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
"""The drawings of the whole system: its parts, a circuit's way, calibration, machines and who is let in."""

from drawing import Conversation, Drawing


def draw_system() -> Drawing:
    """Draws the parts of qrace and what they say to each other."""
    drawing = Drawing(
        "system",
        "A program uses the SDK, which sends circuits to a backend, through a cloud or with a key of its own. "
        "The backend uses the tuner and the control library, which drives the instruments of the chip or their twin.",
        760,
        640,
    )
    drawing.group(16, 16, 728, 112, "Your computer")
    program = drawing.box(36, 52, 190, 60, "Your program", "in one of ten languages")
    sdk = drawing.box(286, 52, 220, 60, "qrace-sdk", "builds, draws, simulates, fits", kind="sdk")
    command = drawing.box(566, 52, 160, 60, "qrace", "the command", kind="sdk")
    drawing.arrow([program.point("right"), sdk.point("left")])
    drawing.arrow([command.point("left"), sdk.point("right")])

    cloud = drawing.box(36, 200, 230, 60, "qrace-cloud", "people, projects, results", kind="cloud")
    drawing.group(16, 326, 728, 178, "Beside the instruments")
    drawing.box(286, 350, 220, 52, "qrace-backend", "queue, bookings, results", kind="backend")
    tuner = drawing.box(60, 430, 220, 56, "qrace-tuner", "calibrates the chip", kind="tuner")
    control = drawing.box(420, 430, 270, 56, "qrace-control", "compiles to pulses and plays them", kind="control")
    drawing.arrow(
        [(330, 112), (330, 230), cloud.point("right")],
        "circuits, counts,",
        "with a token",
        label_at=(330, 162),
        is_double=True,
    )
    drawing.arrow([(208, 260), (208, 388), (286, 388)], "jobs", label_at=(206, 294))
    drawing.arrow([(286, 364), (254, 364), (254, 260)], "results", label_at=(254, 294))
    drawing.arrow([(430, 112), (430, 350)], "circuits, as", "OpenQASM 3,", "with a key", label_at=(430, 240))
    drawing.arrow([(490, 350), (490, 112)], "counts", label_at=(490, 172))
    drawing.arrow([(330, 402), (330, 416), (170, 416), tuner.point("top")])
    drawing.arrow([(462, 402), (462, 416), (555, 416), control.point("top")])
    drawing.arrow([tuner.point("right"), control.point("left")], "programs", on_group=True)

    cluster = drawing.box(60, 564, 180, 56, "Qblox cluster", "microwaves and readout", kind="other")
    rack = drawing.box(260, 564, 180, 56, "Qblox SPI rack", "currents of the couplers", kind="other")
    twin = drawing.box(520, 564, 200, 56, "or qrace-twin", "a simulated chip", kind="control")
    for box in (cluster, rack):
        drawing.arrow([(470, 486), (470, 534), (box.center[0], 534), box.point("top")])
    drawing.arrow([(620, 486), twin.point("top")])
    return drawing


def draw_circuit() -> Drawing:
    """Draws what a circuit becomes on its way to the chip, and what comes back."""
    drawing = Drawing(
        "circuit",
        "A circuit is fitted to the device, sent as OpenQASM 3, made into a schedule, a timed schedule and instructions, "
        "and played as pulses. The readings come back as points, bits and counts.",
        760,
        500,
    )
    drawing.group(16, 16, 728, 112, "qrace-sdk")
    drawing.group(16, 160, 728, 184, "qrace-backend, with qrace-control in it")
    circuit = drawing.box(36, 50, 200, 60, "Your circuit", "h, cx, measure", kind="sdk")
    fitted = drawing.box(280, 50, 220, 60, "The device's circuit", "its gates, its coupled qubits", kind="sdk")
    counts = drawing.box(560, 50, 164, 60, "Counts", "00: 503, 11: 497", kind="sdk")
    schedule = drawing.box(36, 196, 220, 60, "Schedule", "gates and pulses, in order", kind="control")
    timed = drawing.box(36, 272, 220, 56, "Timed schedule", "each pulse with its time", kind="control")
    instructions = drawing.box(300, 272, 220, 56, "Instructions", "a program for each sequencer", kind="control")
    bits = drawing.box(560, 196, 164, 60, "Bits", "0 or 1 for each shot", kind="backend")
    chip = drawing.box(230, 420, 300, 60, "The chip", "played on, and listened to", kind="other")
    drawing.arrow([circuit.point("right"), fitted.point("left")], "fit", on_group=True)
    drawing.arrow([fitted.point("bottom"), (390, 226), schedule.point("right")], "OpenQASM 3", label_at=(390, 144))
    drawing.arrow([schedule.point("bottom"), timed.point("top")])
    drawing.arrow([timed.point("right"), instructions.point("left")])
    drawing.arrow([instructions.point("bottom"), (410, 420)], "pulses", label_at=(410, 380))
    drawing.arrow(
        [chip.point("right"), (642, 450), bits.point("bottom")],
        "a point in the plane for each shot",
        label_at=(620, 380),
    )
    drawing.arrow([bits.point("top"), counts.point("bottom")], "results", label_at=(642, 144))
    return drawing


def draw_calibration() -> Drawing:
    """Draws how a chip is calibrated and kept so."""
    drawing = Drawing(
        "calibration",
        "The tuner goes from node to node: it writes a program, plays it, fits what was measured and keeps the value. "
        "The values become the backend's seed file, with which it runs jobs until the next recalibration.",
        760,
        424,
    )
    drawing.group(16, 16, 728, 250, "qrace-tuner, for one node after another")
    guess = drawing.box(36, 62, 170, 60, "Rough values", "of whoever made the chip")
    program = drawing.box(276, 62, 200, 60, "A program", "that sweeps what is sought", kind="tuner")
    data = drawing.box(546, 126, 178, 60, "A dataset", "what was read back", kind="tuner")
    fit = drawing.box(276, 190, 200, 60, "A fit", "a value and its error", kind="tuner")
    state = drawing.box(36, 190, 170, 60, "The device's values", "better than before", kind="tuner")
    drawing.arrow([guess.point("right"), program.point("left")])
    drawing.arrow(
        [program.point("right"), (635, 92), data.point("top")],
        "played by qrace-control",
        label_at=(610, 78),
        on_group=True,
    )
    drawing.arrow([data.point("bottom"), (635, 220), fit.point("right")])
    drawing.arrow([fit.point("left"), state.point("right")])
    drawing.arrow([state.point("top"), (121, 156), (376, 156), program.point("bottom")], "the next node", on_group=True)
    seed = drawing.box(36, 336, 170, 60, "The seed file", "gates and readout")
    backend = drawing.box(300, 336, 200, 60, "qrace-backend", "runs jobs with them", kind="backend")
    drawing.arrow([state.point("bottom"), seed.point("top")], "once all are done", label_at=(121, 302))
    drawing.arrow([seed.point("right"), backend.point("left")])
    drawing.arrow(
        [backend.point("right"), (732, 366), (732, 266)],
        "recalibrates when due, or when",
        "an administrator asks",
        label_at=(616, 340),
    )
    return drawing


def draw_machines() -> Drawing:
    """Draws what runs on which computer, in three set-ups."""
    drawing = Drawing(
        "machines",
        "On one laptop, the SDK, a backend and the simulated chip. In one laboratory, a computer beside the instruments "
        "with the backend, and the SDK on others with keys. With a cloud, qrace-cloud between programs and several backends.",
        760,
        560,
    )
    drawing.text(20, 30, "One laptop, to learn and to test", "name left")
    drawing.group(16, 42, 728, 98, "Your laptop")
    sdk = drawing.box(36, 74, 190, 52, "Your program", "with qrace-sdk", kind="sdk")
    backend = drawing.box(286, 74, 190, 52, "qrace-backend", "for this computer only", kind="backend")
    twin = drawing.box(536, 74, 190, 52, "qrace-twin", "a simulated chip", kind="control")
    drawing.arrow([sdk.point("right"), backend.point("left")])
    drawing.arrow([backend.point("right"), twin.point("left")])

    drawing.text(20, 184, "One laboratory, whose people have keys", "name left")
    sdk = drawing.box(36, 212, 190, 60, "Their computers", "with qrace-sdk", kind="sdk")
    drawing.group(270, 196, 474, 92, "The computer beside the instruments")
    backend = drawing.box(286, 226, 190, 52, "qrace-backend", "a service", kind="backend")
    cluster = drawing.box(536, 226, 190, 52, "Cluster and SPI rack", "on its network and a cable", kind="other")
    drawing.arrow([sdk.point("right"), (286, 242)], "keys", label_at=(250, 242))
    drawing.arrow([backend.point("right"), cluster.point("left")])

    drawing.text(20, 334, "A cloud, with accounts and several chips", "name left")
    sdk = drawing.box(36, 410, 160, 60, "Their computers", "with qrace-sdk", kind="sdk")
    cloud = drawing.box(276, 410, 190, 60, "qrace-cloud", "on the internet", kind="cloud")
    drawing.group(520, 346, 224, 90, "Beside one chip")
    first = drawing.box(536, 374, 190, 50, "qrace-backend", "and its chip", kind="backend")
    drawing.group(520, 450, 224, 90, "Beside another")
    second = drawing.box(536, 478, 190, 50, "qrace-backend", "and its chip", kind="backend")
    drawing.arrow([sdk.point("right"), cloud.point("left")], "tokens")
    drawing.arrow([first.point("left"), (494, 399), (494, 430), cloud.point("right", 0.33)])
    drawing.arrow([second.point("left"), (494, 503), (494, 450), cloud.point("right", 0.67)])
    drawing.text(320, 500, "The backends connect to it, and open no port")
    return drawing


def draw_access() -> list[Drawing]:
    """Draws the ways a job is let in: through a cloud, with the token of tergite-frontend, and with a key."""
    speakers = {"Your program": "sdk", "qrace-cloud": "cloud", "qrace-backend": "backend"}
    cloud = Conversation("access-by-cloud", "How a job goes through a cloud", speakers, 253, 8)
    cloud.say("qrace-backend", "qrace-cloud", "I connect, with my key")
    cloud.say("Your program", "qrace-cloud", "a new job, with my token")
    cloud.say("qrace-cloud", "Your program", "a token for this job alone", is_answer=True)
    cloud.say("Your program", "qrace-cloud", "the circuits, with that token")
    cloud.say("qrace-cloud", "qrace-backend", "the circuits, signed with my key")
    cloud.say("qrace-backend", "qrace-cloud", "it is done, and what it gave")
    cloud.say("Your program", "qrace-cloud", "is it done?")
    cloud.say("qrace-cloud", "Your program", "the results", is_answer=True)

    speakers = {"Your program": "sdk", "tergite-frontend": "other", "qrace-backend": "backend"}
    token = Conversation("access-by-token", "How a job is let in with the token of an account", speakers, 253, 8)
    token.say("Your program", "tergite-frontend", "a new job, with my app token")
    token.say("tergite-frontend", "qrace-backend", "a token for it, signed with my key")
    token.say("qrace-backend", "tergite-frontend", "the job's token", is_answer=True)
    token.say("tergite-frontend", "Your program", "where to send it, and its token", is_answer=True)
    token.say("Your program", "qrace-backend", "the circuits, with the job's token")
    token.say("qrace-backend", "tergite-frontend", "it is done, signed with my key")
    token.say("Your program", "tergite-frontend", "is it done?")
    token.say("tergite-frontend", "Your program", "the results", is_answer=True)

    speakers = {"Your program": "sdk", "qrace-backend": "backend"}
    key = Conversation("access-by-key", "How a job is let in with a registered key", speakers, 380, 6)
    key.note("Your program", "makes a pair of keys, and keeps the private one")
    key.note("qrace-backend", "its administrator registers the public one")
    key.say("Your program", "qrace-backend", "the circuits, each request signed with my private key")
    key.note("qrace-backend", "checks signature, time and network")
    key.say("Your program", "qrace-backend", "is it done?")
    key.say("qrace-backend", "Your program", "the results", is_answer=True)
    return [cloud.end(), token.end(), key.end()]
