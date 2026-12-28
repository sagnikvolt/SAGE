# SAGE

**Sagnik Advanced Graphics Engine**: animated wallpapers for Windows 10 and 11 that stay light on memory.

![Six of the wallpapers with their clocks, calendars, tasks and timers](docs/demo.webp)

Small GPU shaders draw every scene live behind the desktop icons, and an app lets you pick them. There is no browser engine
and no video decoder, which is where other tools spend their memory. The program is written in Rust, the scenes in HLSL.

- **About 55 to 115 MB of memory** while a wallpaper runs, widgets included: richer scenes need more. The download is
  10 MB. Read from the PC usage widget at 1920 x 1080 on Windows 11; yours can differ with the screen and the graphics driver.
- **Made for slower PCs too**: if the graphics card cannot keep up, SAGE lowers sharpness and smoothness by itself, and it
  works without a usable graphics card.
- **Stops drawing** while windows cover the desktop, the PC is locked or the display is off.
- **A hundred wallpapers, fourteen widgets each**, drawn to match: clock, calendar, notes, tasks, focus timer and more.
- **Free and open**, with no account, adverts or tracking. See [PRIVACY.md](PRIVACY.md).

![The gallery](docs/gallery.png)

## Install

Download `SAGE-<version>.msi` from the [latest release](https://github.com/sagnikvolt/SAGE/releases/latest) and open it. It needs no administrator, and the gallery opens when it is done.
The installer is not signed, so Windows may show "Windows protected your PC": choose **More info**, then **Run anyway**.

To update, install the newer version over the old one; your settings stay. To remove it, use Windows Settings > Apps.

## Use

Click a scene and it is on your desktop. Close the gallery and only the light wallpaper process stays.

- Wallpapers: the best looking come first, in an order that three AI judges voted for. Pick a collection such as Nature or
  Space, and click the heart on the ones you love. Each card says how much power its wallpaper uses.
- Forty are there from the start, with the best ones among them. The other sixty have a small arrow: click one and SAGE gets
  its painting, about 0.7 MB, and puts it on. "Download all" in the Updates tab gets every one of them, 41 MB.
- Day & night puts on a wallpaper that fits the hour: bright by day, warm in the evening, dark and calm at night.
- Widgets tab: fourteen widgets for every wallpaper, drawn to belong in that scene: clock, PC usage, battery, date,
  calendar, notes, tasks, timer, countdown, world clock, moon, year, water and a daily line. Pick one to show it, and give
  it another of eight looks and nine colours. There are 21 more clocks for any wallpaper.
- Write notes and tasks in the app; tick tasks, start the timer and count glasses of water right on the desktop. The timer
  has focus rounds with breaks, a plain countdown and a stopwatch.
- PC usage is what SAGE itself is using, on a scale that magnifies small numbers.
- Drag a widget on the preview to move it, or pull its corner to resize it. Widgets keep clear of each other and of your
  desktop icons. Each wallpaper remembers its own places; "Undo" takes a step back and "Reset layout" returns them all.
- Updates tab: says whether there is a newer SAGE, with a table of what it changes. It looks once a day and tells you once;
  you decide when to download it. The wallpapers that are not on your PC yet are there too. The daily look can be switched off. The Microsoft Store version is updated by the Store.
- Tray icon: click to open the gallery, right-click for a quick menu.
- Keyboard in the gallery: Tab or arrow keys to move, Enter to choose, Esc to close.
- Drawing stops while windows cover the desktop, the PC is locked, or the display is off.
- If the wallpaper ever stands still, Settings has a "Reset" button. Your widgets and notes stay.
- It never changes your normal wallpaper. Turn it off, and that is what you see again.
- Downloaded paintings are in the folder `paintings` beside the program. Settings are saved in `sage.ini` there; drawing errors go to `sage.log`, and what it knows about updates to
  `sage.update` and `sage.news`. Notes, tasks and the timer are in `sage.desk`, on this PC only.

## A name in the scenery

Set `name=` in `sage.ini` (up to 16 characters), then restart the wallpaper. The scenes build it into the picture so that it
is hidden: found on a second look, not at first sight. Leave it empty to turn it off.

In Night Train single puffs of steam take the shape of one letter after another, and Snowfall signs a heart with "by ...".
Aurora, Silk, Sunset, Rainy Window, Galaxy, Neon Drive and Sheep War show no letters: they bend their own pattern into an S,
and only when the name begins with S.

## Build

With Rust and the Visual Studio C++ build tools:

    cargo build --release

This makes `target\release\sage.exe`, with every painting in it. For the small installer, whose other paintings are downloaded, with Python 3.10 to 3.12:

    py -3.10 installer/build.py

This makes `installer/SAGE-<version>.msi`. `python installer/store.py` makes the Microsoft Store package. For each release raise `version` in `Cargo.toml` and
write what is new in `news.txt`, the table on the Updates tab. After a painting was added or changed, push it and run
`python installer/paintings.py COMMIT` with that commit: it lists what the public program downloads, with the SHA-256 of each.

`cargo test --release` needs a Direct3D 11 PC.

## Code

- `src/main.rs`: settings and the wallpaper process (`--background`)
- `src/gallery.rs`: the gallery window
- `src/gfx.rs`: Direct3D, shared by both
- `src/widgets.rs`, `src/widgets/`: the widgets, one file for each wallpaper; `show.rs` moves them on the graphics card
- `src/petal.hlsl`, `src/petal/`: the 26 newer scenes; eight of them move AI-made paintings
- `src/more/`: the 55 newest scenes and new versions of older ones, each a painting with a shader; `kit.hlsl` is what they share
- `src/day.rs`: which wallpaper fits the hour
- `src/clock.rs`: the other clock styles, and the canvas that widgets are painted on
- `src/desk.rs`: notes, tasks, the timer and the rest that widgets show; `src/widgets/more.rs` draws them, `skin.rs` has the looks
- `src/usage.rs`: what the usage widget measures
- `src/name.rs`: the letters for the hidden name
- `src/shell.rs`: desktop, tray icon and start-up entry
- `src/update.rs`: looks for a new version, in a short-lived process of its own (`--check-update`)
- `src/paintings.rs`: gets the paintings that are not in the program, in a process of its own (`--get-paintings`)
- `src/store.rs`: what differs in the Microsoft Store version
- `src/scenes.hlsl`, `src/interface.hlsl`, `src/widgets.hlsl`: the scenes, the app's window and the widgets, in the GPU's shader language

A few private scenes are not part of this code; `build.rs` leaves them out when their files are missing (`cfg(extras)`).

## Add a scene

The easy way: put a painting `NNN.jpg` and a shader `NNN.hlsl` with a free number below 300 in `src/more/`. The first lines of the
shader say its name, collections, colours and clock; any file there shows how. The app finds it by itself.

Without a painting: write a pixel shader in `src/scenes.hlsl`, then list its name in `build.rs` and in `SCENES` in `src/main.rs`.
In `src/clock.rs`, give it clock colours and a place in `LOOKS`. Its widgets are a file in `src/widgets/`, listed in `FACES`
in `src/widgets.rs`; `night_train.rs` is a good one to start from.
It appears in the gallery and the tray menu by itself.

## Contribute

Scenes, clocks, fixes and ideas are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

[MIT](LICENSE). SAGE collects no data: see the [privacy policy](PRIVACY.md).
