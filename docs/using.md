# Using Mujina

Enter Xbox mode, and Steam opens. On a OneXPlayer, nothing needs setting up, but the desktop button
works only while OneXConsole runs, because OneXConsole sends its keys. Everything else is in
**Mujina Settings**, in the Start menu.

Most changes apply at once, also in Xbox mode. A change to the launcher, to Steam's options or to
*Black screen while the launcher starts* applies the next time you enter Xbox mode. After each
change, a short message says which.

In Xbox mode, the desktop button opens the Steam menu, or the Steam overlay in a game. In another app
it goes back to the game or to Big Picture. Outside Xbox mode it still shows the desktop.

The Wi-Fi icon only shows the network. You can't change networks in Steam; use Windows for that.

## The pages

### Status

Shows whether everything Mujina depends on works, and what it found on the device.

![Mujina Settings, Status](images/settings-status.png)

### Setup

Here you choose what starts in Xbox mode, the device button, and what Mujina fixes in Steam. *Black
screen while the launcher starts* replaces Xbox mode's own background and is off by default.

![Mujina Settings, Setup](images/settings-setup.png)

*Advanced*, at the end of the page, has key combinations and timings. Most people never need it.

### System

Shows whether Mujina is the home app, and what Windows allows it. You can also give the home app
back here, or remove Mujina.

![Mujina Settings, System](images/settings-system.png)

### Help

Shows the log and sets the language.

## Open the settings in Xbox mode

Add `mujina-settings.exe` from `%LOCALAPPDATA%\Microsoft\WindowsApps` to Steam as a non-Steam game.
The *System* page shows the full path. From Big Picture, the settings open in full screen and work
with the controller.

## Another handheld

If the extra button of your handheld sends a key combination, choose *Setup → Teach Mujina your
button → Capture* and press it. If Capture sees nothing, or to have the button work for everyone with
your handheld, see [Supporting another device](new-device.md) or open a
[device report](https://github.com/Tokahiro/mujina/issues/new/choose).

## Another launcher

Under *Setup → Your launcher*, choose *Another launcher* and enter its program. Mujina then starts
it in Xbox mode, brings it to the front and starts it again after a crash. In the launcher, the
device button sends `Esc`. Mujina can't tell when a game of that launcher runs.

Mujina does not restart a launcher, Steam included, that ends within 30 seconds of its start, so that
a broken one can't loop.

## Change settings by hand

The settings are in a text file, `config.toml`. You can edit it, or change one value from a
terminal:

```
mujinactl config set launcher.steam.wifi_indicator false
```

`mujinactl config show` prints the file. A mistake in it never stops Steam from starting: Mujina
skips a setting it can't read, or the whole file if it is no valid TOML, and `mujinactl doctor` says
so.

## When something doesn't work

```
mujinactl doctor    # checks everything Mujina depends on, also writes doctor.txt
mujinactl paths     # shows the folder of the settings, the log and doctor.txt
```

To report a bug:

1. Turn on *Help → Write down everything*.
2. Make the problem happen again, then run `mujinactl doctor`.
3. Open an [issue](https://github.com/Tokahiro/mujina/issues/new/choose) and attach `mujina.log`,
   `mujina.log.1` if there is one, and `doctor.txt`.

Report a security problem [in private](../SECURITY.md#reporting-a-vulnerability) instead.
