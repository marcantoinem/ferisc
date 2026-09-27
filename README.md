# FeRISC

The goal is to make a simple processor with a really fast and deterministic computation.

Will try to implement a RISC-V rv32ec

## Usage

```sh
make test        # Simulate osp_unit with Marlin; write build/osp_unit.vcd
make waveform    # Run the simulation and open its waveform in Surfer
make project     # Compile Spade and create the Vivado project
make gui         # Create the project and open it in Vivado
make bitstream   # Compile, synthesize, implement, check timing, write bitstream
make hardware    # Discover the connected xc7z020 over JTAG
make program     # Build and program the connected FPGA (volatile)
```
