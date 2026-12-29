<p align="center"><img src="docs/images/mujina.svg" width="112" alt=""></p>

# Mujina 狢

[![CI](https://github.com/Tokahiro/mujina/actions/workflows/ci.yml/badge.svg)](https://github.com/Tokahiro/mujina/actions/workflows/ci.yml)

Mujina makes a Windows 11 handheld start straight into Steam. It registers as the home app of Xbox
mode, Windows' full screen mode for gaming, and opens Steam Big Picture in its place. It is written
in Rust. The name, 狢, is a shapeshifter from Japanese folklore: Windows wants a gaming home app
there, so Mujina takes that shape and starts Steam.

![Mujina Settings, the Status page: everything Mujina needs is in order, all 10 checks passed. Below are the handheld, its button, the launcher and the Wi-Fi icon fix.](docs/images/settings-status.png)

*Mujina Settings on a OneXPlayer 3. In daily use you see Steam, not Mujina.*

## Features

- Entering Xbox mode starts Steam Big Picture, or switches a running Steam to it. If Steam crashes,
  Mujina starts it again
- The OneXPlayer's desktop button opens the Steam menu, and the Steam overlay in a game. In another
  app it leads back to the game or to Big Picture. On the desktop it still shows the desktop
- Big Picture shows your Wi-Fi network and its signal. Without Mujina, Steam on Windows shows Wi-Fi
  as disconnected. You still can't change networks in Steam
- Steam's "game is starting" screen stays in front until the game appears
- A settings app for touch and controller, full screen in Xbox mode

Mujina is tested on one device, the OneXPlayer 3, whose button needs OneXConsole running. On
another handheld, you teach it the extra button once in the settings, if that button sends a key
combination. It can start another launcher than Steam, but the Wi-Fi icon, the overlay and the
"game is starting" screen need Steam. The settings speak English and German.

I wrote Mujina because I wanted my OneXPlayer 3 to work like SteamOS. [AnyFSE] and [OmniConsole] did
this for Xbox mode before, and Mujina is heavily inspired by them. I recommend AnyFSE for most
people: more people use it, it supports more launchers and devices, and it is more mature.

## Goals

- Switch the handheld on and be in Steam, without seeing the desktop.
- No processor time while nothing happens. In Xbox mode, Mujina sleeps until Windows reports an
  event. The one exception is short: when Steam starts or changes, Mujina tries to reach Steam's
  interface, for two minutes at most. When you leave Xbox mode, it writes the processor time it used
  into its log. Mujina Settings reads the controller, but only while its window is open.
- No code injected into another program's process, no reading of its memory, no driver and no
  Windows service.
- One file to install, with nothing else to download.

For the Wi-Fi icon and the "game is starting" screen, Mujina uses Steam's debugging port. Through it,
Mujina runs small scripts in Steam's own interface. The port has no password.
[SECURITY.md](SECURITY.md#while-running) has the risk and the switch to turn it off.

## Installation

Mujina needs Steam and an x64 PC with Windows 11 24H2 or later, where Settings > Gaming > Xbox mode
has the choice "Choose home app". Windows has it
[on handhelds only](https://support.microsoft.com/en-us/servicing/os/windows/docs/2025/10/windows-gaming-full-screen-experience).
On other PCs, or if your handheld lacks it, the [Xbox Full Screen Experience Tool] unlocks it. Read
that tool's warning first, because it changes Windows deeply.

1. Download `Mujina-Setup-vX.Y.Z.exe` from the [latest release] and run it. SmartScreen warns,
   because Mujina uses its own certificate: choose "More info", then "Run anyway".
2. Choose "Install". Windows asks for administrator rights once.
3. Enter Xbox mode. Steam opens.

To update, run a newer Setup. To uninstall, open Mujina Settings > System and choose "Remove Mujina".
[Installing Mujina](docs/install.md) covers the location prompt, an install without a window, and
what to do when Smart App Control blocks Setup.

> [!WARNING]
> Setup turns on Windows' Developer Mode and makes Windows trust Mujina's certificate. Both stay when
> you uninstall Mujina. Read [SECURITY.md](SECURITY.md) first.

## Documentation

- [Using Mujina](docs/using.md): the settings, another handheld or launcher, and what to do when
  something doesn't work
- [Installing Mujina](docs/install.md)
- [What Mujina changes on your system](SECURITY.md#what-mujina-changes-on-your-system) and
  [reporting a vulnerability](SECURITY.md#reporting-a-vulnerability)
- [Building, testing and code rules](CONTRIBUTING.md)
- [Architecture](docs/architecture.md)
- [Adding a device](docs/new-device.md) and [adding a launcher](docs/new-launcher.md)
- [Tests on a device](docs/on-device-checklist.md)
- [Signing](docs/signing.md)
- [Decisions (ADRs)](docs/adr/README.md)
- [Changelog](CHANGELOG.md)

## AI use

Of course I use AI, like every other tool that helps me develop. Algorithms have helped with
coding for a long time: autocomplete, refactoring tools, linters, formatters, the compiler's
"did you mean …?". To me, coding agents are the next step of the same thing. I also ask an AI
chat to find things and help me debug (sorry, Stack Overflow), to name things (I hate naming
things), and to write commits and docs, which dyslexia doesn't make easier. I am a software
engineer, not a designer, so Claude definitely helped me with the design.

## License

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option. [NOTICE](NOTICE) names the
fonts, icons and other third-party material. Mujina is not affiliated with Valve, Microsoft or
One-Netbook (OneXPlayer).

Mujina Settings and Mujina Setup are built with [Slint](https://slint.dev), under its royalty-free
license, which asks for this badge:

<a href="https://slint.dev"><img src="https://slint.dev/logo/MadeWithSlint-logo-whitebg.png" height="80" alt="Made with Slint"></a>

[AnyFSE]: https://github.com/ashpynov/AnyFSE
[OmniConsole]: https://github.com/8bit2qubit/OmniConsole
[Xbox Full Screen Experience Tool]: https://github.com/8bit2qubit/XboxFullScreenExperienceTool
[latest release]: https://github.com/Tokahiro/mujina/releases/latest
