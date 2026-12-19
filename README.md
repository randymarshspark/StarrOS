# StarrOS v1.0 (Powered by the Sun Kernel)

**Author:** Dumb Otter (`dumbotter`)  
**License:** GNU General Public License v3.0 (GPLv3)

**StarrOS** is a 64-bit bare-metal UEFI unikernel operating system written from scratch in `#![no_std]` Rust with zero Linux dependencies.

## Features
* **14 Full-Screen Bare-Metal Apps (`app list` / `app info <name>`):**
  * `web` — **StarrWeb** graphical layout browser with bare-metal TCP/IP, DNS lookup, inline PNG & LZW GIF image decoding, and live FrogFind web search
  * `matrix` — Digital green code rain screensaver
  * `snake` — Classic arcade Snake with PC speaker sound effects
  * `piano` — 10-key (`1`–`0`) visual synthesizer
  * `paint` — Etch-A-Sketch pixel art studio (`Space` toggles pen)
  * `3d` — Real-time fixed-point 3D wireframe cube engine
  * `space` — Starr Defender laser space shooter
  * `brick` — Starr Breaker neon paddle & brick smasher
  * `flappy` — Flappy Starr gravity & pipe runner
  * `dino` — Starr Runner desert hurdle & meteor runner
  * `cosmos` — Orbital planetarium & comet gravity simulator
  * `life` — Conway's Game of Life cellular automata
  * `beats` — 16-step beatbox drum & synth sequencer
  * `zen` — Symmetrical kaleidoscope mandala generator
* **Persistent Multi-File Filesystem (`StarrFS v2` on `disk.img`):** `mkdir`, `cd`, `files`/`ls`, `write`, `open` (smart unique-filename resolution), `del` (`Y/n`), `del -noask`, `format`, and `info_stspace`.
* **Account Setup & Security:** First-time username/password setup, masked login screen, `/setup` -> `start` `[Y/n]` device configuration wizard, and automatic `/setup` cleanup.
* **Bare-Metal Hardware Drivers:** UEFI linear framebuffer with 200-line scrollback (`Up`/`Down`), PS/2 keyboard (`Port 0x60`), PIT Channel 2 PC speaker audio (`play test_audio`, `beep`, `meow`), `CPUID` silicon detection (`info_all`), ATA PIO disk I/O (`Port 0x1F0`), and Realtek `RTL8139` PCI Ethernet + `smoltcp` TCP/IP/DNS (`info_net`, `ping`, `fetch`).

## Building & Running in QEMU
```bash
cargo +nightly -Z bindeps run
```
