# Unified GPU Control (UGC) v1.8.0

**GPU management, monitoring, and supported hardware protection in one Linux application.**

Designed for Linux users, including gamers transitioning from Windows who want a familiar alternative to MSI Afterburner or ASUS GPU Tweak III.

Unified GPU Control brings together three useful tools in a single graphical interface:

- **LACT** — GPU information, monitoring, performance tuning, and fan controls.
- **MangoHud** — In-game performance overlay configuration.
- **ASUS ROG Astral Guard / Sense Pin** — Compatible GPU power connector monitoring and independent emergency protection integration.

UGC is an independent, community-developed application built upon the open-source LACT project.

## All-in-One GPU Management for Linux Gaming

Unified GPU Control (UGC) is a free, open-source GPU management, overclocking, undervolting, hardware monitoring and gaming performance utility for Linux.

Designed for PC gamers, hardware enthusiasts, overclockers and Windows users transitioning to Linux, UGC provides a familiar alternative to the workflows offered by MSI Afterburner, ASUS GPU Tweak III, EVGA Precision X1 and RivaTuner Statistics Server (RTSS).

UGC combines established Linux GPU management technologies into one graphical application, reducing the need to switch between multiple tools while gaming.

### Key Benefits

- AMD Radeon and NVIDIA GeForce GPU management through LACT.
- GPU overclocking, undervolting, power limits and fan control on supported hardware.
- Real-time GPU monitoring, including temperatures, clock speeds, utilization and power consumption.
- GPU hotspot and VRAM temperature monitoring where supported.
- MangoHud graphical configuration, in-game FPS monitoring and FPS limiting.
- Custom performance overlay colors and unified HDR OSD brightness adjustment.
- ASUS ROG Astral 12V-2x6 power connector monitoring and independent emergency protection integration.
- Astral Guard protection verification and supported recovery following Linux kernel updates.
- System tray support for convenient access while gaming.
- Reduced application memory usage and unnecessary persistent status logging.

Hardware-specific capabilities depend on the GPU, graphics driver and supporting software.

### Download UGC v1.8.0 Stable

**[Download Unified GPU Control for Linux x86_64](https://github.com/Donta1979/Unified-GPU-Control/releases/tag/V1.8.0)**

[View all releases](https://github.com/Donta1979/Unified-GPU-Control/releases) | [Report an issue](https://github.com/Donta1979/Unified-GPU-Control/issues)

## Screenshots

### Hardware Information
![UGC Hardware Information](res/screenshots/hardware-info.png)

### GPU Overclocking
![UGC GPU Overclocking](res/screenshots/overclocking.png)

### MangoHud Configuration
![UGC MangoHud](res/screenshots/mangohud-osd.png)

### ASUS ROG Astral Guard
![UGC Astral Guard](res/screenshots/astral-guard.png)

<details>
<summary><strong>Additional screenshots — click to expand</strong></summary>

### Historical Graphs
![UGC Historical Graphs](res/screenshots/historical-graphs.png)

### Thermals
![UGC Thermals](res/screenshots/thermals.png)

### Voltage/Frequency Curve Editor
![UGC Voltage/Frequency Curve Editor](res/screenshots/vf-curve-editor.png)

### Software Information
![UGC Software Information](res/screenshots/software-info.png)

### Display Information
![UGC Display Information](res/screenshots/display-info.png)

</details>

## Features

### GPU Management — LACT
- GPU hardware and software information.
- GPU performance monitoring and historical graphs.
- Supported GPU clock, power, voltage, and fan controls.
- Voltage/frequency curve editing where supported.

Available controls depend on the GPU, driver, and LACT daemon.

### MangoHud
- Graphical configuration for supported MangoHud options.
- Compact native FPS limiter (0 disables the limit).
- Custom OSD text colors and HDR dimmer.
- Overlay positioning, background opacity and viewport preview.
- Convenient access to in-game monitoring settings.

MangoHud must be installed and available in the game's environment.

Some NVIDIA temperature readings, including VRAM and hotspot temperatures, may be unavailable in MangoHud. Supported readings remain available through LACT in UGC.

### ASUS ROG Astral Guard / Sense Pin
- Power connector monitoring on compatible ASUS ROG Astral hardware.
- Per-pin current and voltage readings when supported.
- On-demand driver, sensor, and guard service status while the Astral page is visible.
- Live UGC status readings are handled in RAM instead of redundant persistent status logging, avoiding unnecessary SSD writes.
- Integration with independently running Astral Guard protection.

**Important:** UGC is not a substitute for the independent emergency shutdown service. Always verify that Astral Guard is operational outside the graphical application.

### Additional Functionality
- Settings export and import.
- Linux Flatpak packaging.
- UGC application branding and desktop launcher.

## Development and Test Hardware

Unified GPU Control was developed and tested on modern enthusiast-grade PC gaming hardware, including NVIDIA Blackwell graphics, AMD Ryzen X3D processors, PCIe Gen5 storage and an HDR1000 gaming display.

| Component | Development Hardware |
| --- | --- |
| Graphics Card | ASUS ROG Astral NVIDIA GeForce RTX 5090 OC Edition |
| GPU Architecture | NVIDIA Blackwell |
| Processor | AMD Ryzen 9 9850X3D |
| Motherboard | ASUS ROG Crosshair X870E Dark Hero |
| Memory | G.SKILL Trident Z5 Royal Neo 48GB DDR5-6000 CL26 |
| Primary Storage | WD_BLACK SN8100 4TB PCIe Gen5 NVMe SSD |
| Power Supply | ASUS ROG Thor II 1200W Platinum |
| CPU Cooling | ASUS ROG Ryujin III 360 ARGB |
| Chassis | ASUS ROG Hyperion |
| Display | ASUS ROG Swift PG35VQ |
| Display Specifications | 3440x1440 Ultrawide, 200Hz maximum, HDR1000 |
| Operating System | Bazzite Linux |
| Desktop Environment | KDE Plasma |
| Display Protocol | Wayland |
| Graphics Driver | NVIDIA Open Kernel Modules |

Development focuses on real-world Linux gaming, modern GPU architectures, high-performance hardware, HDR gaming and enthusiast GPU management.

This is the primary development and testing configuration, not a minimum system requirement. UGC supports other compatible AMD and NVIDIA graphics cards through its underlying technologies.

## Performance and Resource Efficiency

UGC v1.8.0 Stable improves application responsiveness and reduces unnecessary resource consumption.

Measured on the development Bazzite system with the graphical interface running under comparable conditions:

| Measurement | RAM Usage |
| --- | ---: |
| Previous UGC build | 268.7 MB |
| UGC v1.8.0 Stable | 149 MB |
| Memory saved | 119.7 MB |
| Measured reduction | Approximately 44.5% |

Actual memory usage will vary depending on hardware, software and application state.

Redundant UGC-specific persistent status logging has been removed. Live status information is collected on demand and handled in RAM, avoiding unnecessary continuous diagnostic writes to SSDs.

Existing upstream services retain their intended functionality, including independent Astral Guard hardware protection when the UGC graphical interface is closed.

## HDR Gaming and MangoHud Performance Overlays

Performance monitoring overlays can appear excessively bright on HDR gaming displays.

UGC provides a unified HDR OSD dimmer that adjusts multiple MangoHud overlay text colors together, eliminating the need to individually adjust every color when reducing overlay brightness.

Individual color customization remains available.

This provides convenient control over overlay readability during SDR and HDR gaming without changing the game's graphical settings or the display's HDR calibration.

## ASUS ROG Astral and RTX 5090 Hardware Protection

Modern high-performance graphics cards introduce additional hardware monitoring requirements beyond conventional GPU temperature and fan monitoring.

For compatible ASUS ROG Astral graphics cards, UGC integrates Astral Guard and Sense Pin monitoring, providing graphical access to supported individual 12V-2x6 connector pin readings and hardware protection status.

Linux operating system and kernel updates can disrupt externally installed kernel modules. UGC includes protection verification and supported recovery mechanisms designed to identify missing or incompatible Astral monitoring components.

Existing Astral Guard installations are preserved rather than forcibly replaced.

Emergency warnings and shutdown protection remain the responsibility of the independent Astral Guard services, not the UGC graphical interface.

## Linux Gaming Compatibility and Testing

**December 4, 2026:** UGC v1.8.0 Stable successfully passed Bazzite operating system update testing and remained fully functional following the update.

UGC is primarily developed and tested on Bazzite Linux with KDE Plasma and NVIDIA graphics.

The project also includes automated Fedora and Ubuntu build checks. Successful builds do not constitute full runtime compatibility certification for those distributions.

Stable release testing on the development system included GPU monitoring, MangoHud configuration, FPS limiting, HDR dimming, system tray operation and independent Astral Guard service operation following a reboot.

Fresh-system installation across multiple distributions and deliberate emergency shutdown activation have not yet been independently validated.

## Installation

UGC is packaged for Linux x86_64.

1. Download the release archive from the [GitHub Releases page](https://github.com/Donta1979/Unified-GPU-Control/releases).
2. Extract the archive.
3. Open a terminal in the extracted directory.
4. Run:

```bash
./install.sh
```

Follow the installer prompts.

The installer handles the UGC Flatpak installation and checks for an existing installation. Some supporting components may require additional installation or authorization.

Existing installations and supporting components are checked by the installer. Always verify independent Astral Guard protection after installation or an operating system update.

## Commands and shortcuts

See the in-app About dialog for the command reference. Launch the Flatpak with `flatpak run io.github.Donta1979.UnifiedGPUControl`. For command-line access, use `flatpak run --command=ugc io.github.Donta1979.UnifiedGPUControl cli --help`.

Steam launch options: `mangohud %command%`. For a native game from a terminal: `mangohud GAME`. MangoHud must be available in the game's environment.

UGC shortcuts: Ctrl+, (Preferences), Ctrl+G (Historical Graphs), Ctrl+P (Process Monitor), Ctrl+Q (Quit).

## Requirements

- Linux x86_64.
- Flatpak.
- A supported AMD or NVIDIA GPU and compatible drivers for the desired controls.
- LACT daemon for GPU management.
- MangoHud for its corresponding features.

The ASUS ROG Astral Guard integration is optional and requires compatible hardware and its supporting driver and protection services.

UGC was developed and tested primarily on Bazzite Linux with KDE. Other Linux distributions and desktop environments may require additional testing.

## Why I Created UGC

My background is in AAA game development, where I worked as an environment artist and 3D modeler. While working with Autodesk Maya, I used MEL and some Python to build small tools that simplified repetitive tasks and improved my workflow.

After moving to Linux and choosing Bazzite, I found myself dealing with a different kind of workflow problem.

I wanted to monitor and protect my ASUS ROG Astral graphics card without constantly relying on terminal commands. After operating system updates disrupted parts of my Astral Guard setup, I wanted a simple graphical way to check whether the driver and emergency protection services were actually running.

That started as a small Astral Guard management interface.

From there, I wanted to bring together the GPU controls I already used through LACT, MangoHud configuration, and Astral Guard monitoring into one application.

That became **Unified GPU Control**.

My goal is to make these tools more accessible to Linux users, especially people who want powerful GPU controls without needing to become Linux administrators just to use them.

UGC is a free, open-source project built on the work of other developers.

## Project Status

**Version:** 1.8.0

See the GitHub Releases page for published builds and release status.

Some hardware-specific features require compatible devices and supporting software. Features shown in screenshots may not be available on every system.

## Credits and Attribution

UGC builds upon existing open-source projects and components.

- **LACT**, originally developed by Ilya Zlobintsev: https://github.com/ilya-zlobintsev/LACT
- **MangoHud**: https://github.com/flightlessmango/MangoHud
- **Astral Guard / Astral hardware monitoring:** Integration with the corresponding hardware monitoring and protection components.

AI-Assisted Development

UGC was developed with AI assistance under human direction, with human review, hardware testing, and validation. The application itself does not require or use generative AI during operation.

UGC is an independent derivative of LACT and is not an official LACT release.

The original LACT license and copyright notice are preserved in `LICENSE`. The original project README is retained in `docs/LACT-Original-README.md`.

The respective upstream projects retain their own authorship, licenses, and trademarks.

## Hardware Safety

GPU tuning and power-related changes can affect system stability and hardware operation.

UGC displays information from supporting tools and services but cannot guarantee protection against hardware faults.

For ASUS ROG Astral systems, the independent Astral Guard service and emergency shutdown mechanism must be installed, enabled, and verified separately. Astral Guard protection operates independently of the UGC interface and must remain operational when UGC is closed.

## Contributing

Bug reports, reproducible issues, suggestions, and pull requests are welcome at the [UGC issue tracker](https://github.com/Donta1979/Unified-GPU-Control/issues). For upstream LACT reference material, see [the documentation index](docs/Navigation.md).

Please include your Linux distribution, GPU, driver version, and relevant logs when reporting technical issues.
