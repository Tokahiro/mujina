<p align="center"><img src="docs/images/mujina.svg" width="112" alt=""></p>

# Mujina 狢

[![CI](https://github.com/Tokahiro/mujina/actions/workflows/ci.yml/badge.svg)](https://github.com/Tokahiro/mujina/actions/workflows/ci.yml)

Mujina makes a Windows 11 handheld start straight into Steam. It registers as the home app of Xbox
mode, Windows' full screen mode for gaming, and opens Steam Big Picture. It is written in Rust. The
name, 狢, is a shapeshifter from Japanese folklore: Mujina takes the shape of the home app that
Windows wants, and starts Steam.

![Mujina Settings, the Status page: everything Mujina needs is in order, all 10 checks passed. Below are the handheld, its button, the launcher and the Wi-Fi icon fix.](docs/images/settings-status.png)

*Mujina Settings on a OneXPlayer 3. In daily use you see Steam, not Mujina.*

## Features

- Xbox mode opens Steam Big Picture. If Steam crashes, Mujina starts it again
- In Xbox mode, the OneXPlayer's desktop button opens the Steam menu, or the Steam overlay in a game.
  From another app it takes you back to Steam or your game
- Big Picture shows your Wi-Fi network and its signal. Without Mujina, Steam on Windows shows Wi-Fi
  as disconnected
- Steam's "game is starting" screen stays in front until the game appears
- Settings for touch and controller, in English and German

Mujina is tested only on the OneXPlayer 3, whose button needs OneXConsole running. On another
handheld, you can teach it an extra button that sends a key combination. Mujina can start
another launcher, but the Wi-Fi icon, the overlay and the "game is starting" screen need Steam.

I wrote Mujina because I wanted my OneXPlayer 3 to work like SteamOS. It is heavily inspired by
[AnyFSE] and [OmniConsole]. I recommend AnyFSE for most people: more people use it, it supports more
launchers and devices, and it is more mature.

## Goals

- Switch the handheld on and be in Steam, without seeing the desktop.
- No processor time while nothing happens. Mujina's background process sleeps until Windows reports an
  event. Only when Steam starts or changes does it try to reach Steam, for two minutes at most.
- No code injected into another program's process, no driver and no Windows service. For the Wi-Fi
  icon, Steam's menus and the "game is starting" screen, Mujina runs small scripts in Steam's
  interface, through Steam's debugging port. [SECURITY.md](SECURITY.md#while-running) has the risk
  and the off switch.
- One file to install, with nothing else to download.

## Installation

Mujina needs Steam and an x64 PC with Windows 11 24H2 or later that has "Choose home app" under
Settings > Gaming > Xbox mode. Windows shows it
[only on handhelds](https://support.microsoft.com/en-us/servicing/os/windows/docs/2025/10/windows-gaming-full-screen-experience).
Elsewhere, the [Xbox Full Screen Experience Tool] can unlock it, but read its warning first.

1. Download `Mujina-Setup-vX.Y.Z.exe` from the [latest release] and run it. If SmartScreen warns,
   choose "More info", then "Run anyway".
2. Choose "Install". Windows asks for administrator rights once.
3. Enter Xbox mode. Steam opens. To start like this every time, turn on "Enter Xbox mode on startup"
   in the Xbox mode settings.

To update, run a newer Setup. To uninstall, open Mujina Settings > System and choose "Remove Mujina".

> [!WARNING]
> Setup turns on Windows' Developer Mode and makes Windows trust Mujina's certificate. Both stay when
> you uninstall Mujina. Read [SECURITY.md](SECURITY.md) first.

## Documentation

- [Using Mujina](docs/using.md), also when something doesn't work
- [Installing Mujina](docs/install.md), also when Windows blocks Setup
- [What Mujina changes on your system](SECURITY.md#what-mujina-changes-on-your-system) and
  [reporting a vulnerability](SECURITY.md#reporting-a-vulnerability)
- [Building, testing and code rules](CONTRIBUTING.md) and [architecture](docs/architecture.md)
- [Adding a device](docs/new-device.md) and [adding a launcher](docs/new-launcher.md)
- [Tests on a device](docs/on-device-checklist.md) and [signing](docs/signing.md)
- [Decisions (ADRs)](docs/adr/README.md) and [changelog](CHANGELOG.md)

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
