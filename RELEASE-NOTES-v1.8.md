# Unified GPU Control - v1.8.0 Stable

An all-in-one GPU management and monitoring application for Linux users,
including gamers transitioning from Windows who want a familiar alternative
to MSI Afterburner or ASUS GPU Tweak III.

UGC combines LACT, MangoHud and ASUS Astral Guard into one convenient interface.

## What's improved since RC1

- Improved Astral Guard responsiveness.
- Removed redundant persistent status logging. Live UGC status readings
  are handled in RAM, avoiding unnecessary SSD writes.
- Reduced unnecessary background activity.
- Restored and streamlined the FPS limiter.
- Added OSD color customization and HDR dimming.
- Improved installation and documentation.

LACT, MangoHud and Astral Guard retain their independent functionality.
Original application and system logging are not disabled.

## Installation

Download and extract the Linux release archive.
Open a terminal in the extracted directory and run:

    ./install.sh

Follow the installer prompts.

Developed and tested primarily on Bazzite Linux with KDE.
Hardware-specific features depend on compatible hardware and drivers.

For requirements, known limitations, hardware safety and upstream credits,
see the [README](README.md).

Thank you to everyone who tested RC1 and provided feedback.
