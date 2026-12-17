# anndyOS
A cozy terminal operating system built for a Raspberry Pi Pico 2 W

![Cabin laying in a forest with a campfire next to it.](assets/banner_showcase.png)
*Banner art by KIRI ([VGen](https://vgen.co/pixelartkiri))*

**Status:** building the core

## Why?
I wanted to have an isolated device I can completely control,
which lets me create a unique feature of my own:
a dynamic banner that uses your real time, weather, and moon phase!

<sub>time and weather use your connected Wi-Fi</sub>

## Specs
- Runs on the Raspberry Pi Pico 2 W.
- Displays on a 320x240px screen (Waveshare Pico-ResTouch-LCD-2.8).
- Text is from your computer (connected over USB).

## Features
All chcked boxes are only done in core

**Commands:**
- [x] `pin`: sets a GPIO pin's output state
- [x] `temp`: reads the chip's tempature
- [x] `help`: shows the command list or information for a command
- [x] `credits`: shows project credits
- [x] `banner`: toggles the banners visibility state


**Banner:**
- [x] Art assets
- [ ] Palettes based off of time of day
- [ ] Dynamic follows the real time and sets the colors
- [ ] Weather effects from the live forecast
- [ ] The moon phase
- [ ] Campfire, lights out late, fireflies, etc

**Terminal:**
- [ ] Flags (`--help`, `--flags`, `--options`, `--screenshot`, `--skip`)
- [ ] Help text taken from help.toml
- [ ] Follow up questions

**Hardware:**
- [ ] Running on the Pico 2 W with the 320x240 screen
- [ ] Typing over USB from a computer
- [ ] Real time over Wi-Fi
- [ ] Settings saved across restarts
- [ ] Login and logout from a real password

## Philosophy
I wanted complete control
and understanding over my own little computer.

This project is an exploration and entrance
into many things I've admired, most notabely:
interacting with the hardware itself (operating system).

The goal was never to have a full computer,
no, it was to have a peice of my
imagination and goals come to exist.
