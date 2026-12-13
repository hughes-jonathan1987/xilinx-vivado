<h1 align="center">Xilinx Vivado - FPGA Design and Implementation Suite on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-3fb950?style=flat" alt="Release 2026"></p>
​
<p align="center"><i>Xilinx Vivado - FPGA synthesis, timing analysis, IP integrator, bitstream generation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Xilinx Vivado on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Get Started on Windows</h2>

<p align="center">
  <a href="https://hughes-jonathan1987.github.io/xilinx-vivado/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About Xilinx Vivado

Xilinx Vivado is AMD's FPGA design suite for synthesis, implementation, and timing analysis. It targets 7 series and newer Xilinx devices, combining RTL entry, IP integration through the IP Integrator, and bitstream generation in a single Windows application.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (1809 or later) | Windows 11 64-bit, latest build |
| CPU | Quad-core x86-64, 2.0 GHz | 8+ cores, 3.0 GHz or higher |
| RAM | 8 GB | 32 GB or more for large devices |
| GPU or network | 1024x768 display, Ethernet for license and updates | 1920x1080 display, dedicated GPU |
| Storage | 50 GB free for a single device family install | 200 GB SSD, full tool install |
| Device support | One installed device family (e.g. Artix-7) | All families plus Vitis and Model Composer |

## Recipes

### Recipe 1: Create a project and target a board

Start a fresh RTL project wired to a known development board so pin constraints come for free.

1. Launch Vivado and click **Create Project** in the welcome pane.
2. Enter a project name and location, keep **RTL Project** selected, and check **Do not specify sources at this time**.
3. On the Default Part page, switch to the **Boards** tab and pick your board (for example Digilent Arty A7).
4. Click **Finish** and confirm the part number in the Project Summary.

**Gotcha:** If your board is missing from the list, install the board files under **Tools > Vivado Store** or add the part manually on the Parts tab.

### Recipe 2: Add RTL sources and run synthesis

Bring Verilog or VHDL files into the project and produce a synthesized netlist.

1. Click **Add Sources**, choose **Add or create design sources**, and select your `.v` or `.vhd` files.
2. Set the top module in the Hierarchy pane by right-clicking the module and choosing **Set as Top**.
3. Click **Run Synthesis** in the Flow Navigator and wait for the run to complete.
4. Open the synthesized design to inspect the elaborated hierarchy.

**Gotcha:** Vivado picks the top automatically and picks wrong on multi-module projects; always verify the top before synthesizing.

### Recipe 3: Build a block design with the IP Integrator

Assemble a processor plus peripherals graphically and generate the wrapper.

1. Click **Create Block Design** in the Flow Navigator and name it.
2. Use **Add IP** to drop in a Zynq or MicroBlaze core, then **Run Connection Automation** to wire clocks and resets.
3. Click **Validate Design** and clear any critical warnings.
4. Right-click the block design in Sources and choose **Create HDL Wrapper**, keeping it managed by Vivado.

**Gotcha:** After editing the block design, regenerate the wrapper with **Generate Output Products** or the build uses a stale wrapper.

### Recipe 4: Apply pin and clock constraints

Lock I/O to package pins and declare clock periods so timing analysis is meaningful.

1. Click **Add Sources**, choose **Add or create constraints**, and create an `.xdc` file.
2. Add `set_property PACKAGE_PIN` and `set_property IOSTANDARD` lines for each port.
3. Add a `create_clock` line naming the port and period in nanoseconds.
4. Run synthesis again, then open the synthesized design and check the I/O Ports tab.

**Gotcha:** Constraint order matters; a `create_clock` placed before the port exists fails silently as an unconstrained path.

### Recipe 5: Run implementation and inspect timing

Place and route the design, then confirm the worst negative slack is acceptable.

1. Click **Run Implementation** and wait for both opt_design and route_design to finish.
2. Open the implemented design when prompted.
3. Open **Timing** under Reports and review the Worst Negative Slack and Total Negative Slack.
4. Expand failing paths in the timing report to locate the launch and capture clock.

**Gotcha:** A green implementation run does not mean timing is met; always read the WNS number rather than the run status icon.

### Recipe 6: Generate the bitstream and program the device

Produce the `.bit` file and load it onto the FPGA over JTAG.

1. Click **Generate Bitstream** and confirm the write_bitstream step completes.
2. Connect the board over USB and open **Hardware Manager**.
3. Click **Open Target > Auto Connect**, then **Program Device** and select the generated bitstream.
4. Verify the LEDs or UART output on the board behave as designed.

**Gotcha:** If Auto Connect finds no target, install the Digilent or FTDI cable drivers and rescan the hardware server.

## FAQ

### Why does Vivado report my clock as unconstrained?

The clock port has no `create_clock` constraint in the active `.xdc` file, or the constraint targets a net name that synthesis renamed. Run `report_clocks` in the Tcl console to see which clocks Vivado recognizes.

### Can I run Vivado without a license file?

WebPACK licensing covers a set of smaller devices and needs only an AMD account login. Larger devices and certain IP require a full license, which you install through the Vivado License Manager.

### What is the difference between the .xpr and .xdc files?
​
The `.xpr` file is the project container listing sources, runs, and settings. The `.xdc` file holds constraints such as pin assignments and clock definitions, and is read during synthesis and implementation.

### How do I recover after deleting a generated IP output?

Select the IP in the Sources pane and click **Generate Output Products**, then **Reset Output Products** if regeneration fails. Regenerating the HDL wrapper afterward fixes most missing-file errors.

## Notes

Xilinx Vivado is a trademark of Advanced Micro Devices, Inc. Device support, licensing tiers, and installer contents differ between releases, so confirm the exact version and device families in the AMD documentation before relying on a given feature.

<!-- m:8e4621aa5d -->
