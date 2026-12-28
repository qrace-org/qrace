# A chip of two qubits on rfqontrol's twin

What it takes to run a circuit of two qubits without hardware, as
[Running on hardware](../../docs/src/running-on-hardware.md) does.

| File | What it is |
|---|---|
| `chip.toml` | The chip: two transmons, a coupler and their resonators, as `two_transmons` of rfqontrol-tuner |
| `wiring.toml` | Which output of the cluster drives and reads what |
| `device.json` | How each gate is played. rfqontrol-tuner calibrated the gates on this chip |
| `hardware.json` | The modules of the cluster and the frequencies they mix to |

The `cz` is a flux pulse of 368 ns at 80 MHz on the coupler, sample by sample. A readout is thresholded halfway
between what the twin reads for 0 and for 1.
