# SAGE

**Sagnik Advanced Graphics Engine**: animated wallpapers for Windows 10 and 11 that stay light on memory.

![The gallery](docs/gallery.png)

Small GPU shaders draw every scene live behind the desktop icons, and an app lets you pick them. There is no browser engine
and no video decoder, which is where other tools spend their memory. The program is written in Rust, the scenes in HLSL.

## Install

Download `SAGE-<version>.msi` from the [latest release](https://github.com/sagnikvolt/SAGE/releases/latest) and open it. It needs no administrator, and the gallery opens when it is done.
The installer is not signed, so Windows may show "Windows protected your PC": choose **More info**, then **Run anyway**.

To update, install the newer version over the old one; your settings stay. To remove it, use Windows Settings > Apps.

## Use

Click a scene and it is on your desktop. Close the gallery and only the light wallpaper process stays.

- Widgets tab: every wallpaper has its own clock, date, PC usage and battery, drawn to belong in that scene. One switch
  shows or hides them all, and each has its own. PC usage is what SAGE itself is using, on a scale that magnifies small
  numbers; it is switched on for each wallpaper, or for all at once.
- "Move widgets" opens the wallpaper full screen, where you drag each widget anywhere. Each wallpaper remembers its own
  places; "Put back" returns them.
- Want another clock? Fourteen more styles are below, with the size and 12 or 24-hour time.
- Tray icon: click to open the gallery, right-click for a quick menu.
- Keyboard in the gallery: Tab or arrow keys to move, Enter to choose, Esc to close.
- Drawing stops while windows cover the desktop, the PC is locked, or the display is off.
- It never changes your normal wallpaper. Turn it off, and that is what you see again.
- Settings are saved in `sage.ini` beside the program; drawing errors go to `sage.log`.

## A name in the scenery

Set `name=` in `sage.ini` (up to 16 characters), then restart the wallpaper. The scenes build it into the picture so that it
is hidden: found on a second look, not at first sight. Leave it empty to turn it off.

In Night Train single puffs of steam take the shape of one letter after another, and Snowfall signs a heart with "by ...".
Aurora, Silk, Sunset, Rainy Window, Galaxy, Neon Drive and Sheep War show no letters: they bend their own pattern into an S,
and only when the name begins with S.

## Build

With Rust and the Visual Studio C++ build tools:

    cargo build --release

This makes `target\release\sage.exe`. For the installer, with Python 3.10 to 3.12:

    py -3.10 installer/build.py

This makes `installer/SAGE-<version>.msi`. `python installer/store.py` makes the Microsoft Store package. Raise `version` in `Cargo.toml` for each release.

`cargo test --release` needs a Direct3D 11 PC.

## Code

- `src/main.rs`: settings and the wallpaper process (`--background`)
- `src/gallery.rs`: the gallery window
- `src/gfx.rs`: Direct3D, shared by both
- `src/widgets.rs`, `src/widgets/`: the widgets, one file for each wallpaper; `show.rs` moves them on the graphics card
- `src/clock.rs`: the other clock styles, and the canvas that widgets are painted on
- `src/usage.rs`: what the usage widget measures
- `src/name.rs`: the letters for the hidden name
- `src/shell.rs`: desktop, tray icon and start-up entry
- `src/store.rs`: what differs in the Microsoft Store version
- `src/scenes.hlsl`, `src/interface.hlsl`, `src/widgets.hlsl`: the scenes, the app's window and the widgets, in the GPU's shader language

A few private scenes are not part of this code; `build.rs` leaves them out when their files are missing (`cfg(extras)`).

## Add a scene

Write a pixel shader in `src/scenes.hlsl`, then list its name in `build.rs` and in `SCENES` in `src/main.rs`.
In `src/clock.rs`, give it clock colours and a place in `LOOKS`. Its widgets are a file in `src/widgets/`, listed in `FACES`
in `src/widgets.rs`; `night_train.rs` is a good one to start from.
It appears in the gallery and the tray menu by itself.

## Contribute

Scenes, clocks, fixes and ideas are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

[MIT](LICENSE). SAGE collects no data: see the [privacy policy](PRIVACY.md).
