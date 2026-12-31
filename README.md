# anndyOS
A cozy terminal operating system built for a Raspberry Pi Pico 2 W

![The anndyOS screen going through a day](assets/banner_showcase.gif)
*Banner scene by KIRI ([VGen](https://vgen.co/pixelartkiri))*

**Status:** Finished v1.0

## Why?
I wanted to have an isolated device I can completely control,
which lets me create a unique feature of my own:
a dynamic banner that changes its colors as time passes!

## Specs
- Runs on the Raspberry Pi Pico 2 W.
- Displays on a 320x240px screen (Waveshare Pico-ResTouch-LCD-2.8).
- Text is from your computer (connected over USB).

## Installing
You need a Raspberry Pi Pico 2 W with headers and a
Waveshare Pico-ResTouch-LCD-2.8. You don't need Rust or any code.

1. Download `anndyos-v1.0.0.uf2` from
   [Releases](https://github.com/Inferuno/anndyOS/releases).
2.  Push the Pico onto the back of the screen, with its USB on the same side as the microSD slot.
3.  Hold the white BOOTSEL button while you plug in the USB.
4.  Drag the file onto that drive. It dissappears, and anndyOS starts.
Your computer might say that it wasn't ejected properly. That is normal dw.

### Typing
What you type shows up on the Pico, not your computer

On a Mac, find its name:
```
ls /dev/cu.usbmodem*
```

Then connect to it, and try `help`:
```
screen /dev/cu.usbmodem<the number>
```

To leave, press Ctrl+A, then K, then Y.
On Linux, it's usually `/dev/ttyACM0`.


## Features

**Commands:**
- [x] `pin`: sets a GPIO pin's output state
- [x] `temp`: reads the chip's temperature
- [x] `help`: shows the command list or information for a command
- [x] `credits`: shows project credits
- [x] `theme`: changes the scene's theme


**Banner:**
- [x] Art assets
- [x] Palettes based on the time of day
- [x] Dynamic changes themes as time passes and sets the colors
- [x] Campfire and cabin window change over time

**Terminal:**
- [x] Flags (`--help`, `--flags`, `--options`, `--screenshot`)
- [x] Help text taken from help.toml

**Hardware:**
- [x] Running on the Pico 2 W with the 320x240 screen
- [x] Typing over USB from a computer

## Philosophy
I wanted complete control
and understanding over my own little computer.

This project is an exploration and entrance
into many things I've admired, most notably:
interacting with the hardware itself (operating system).

The goal was never to have a full computer,
no, it was to have a piece of my
imagination and goals come to exist.

