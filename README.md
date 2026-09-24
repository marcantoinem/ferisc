# FeRISC

The goal of this project is to create a RISC-V processor with many custom peripherals

## Usage

```sh
make project     # Compile Spade and create the Vivado project
make gui         # Create the project and open it in Vivado
make bitstream   # Compile, synthesize, implement, check timing, write bitstream
make hardware    # Discover the connected xc7z020 over JTAG
make program     # Build and program the connected FPGA (volatile)
```
