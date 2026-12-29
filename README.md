# SAGE

**Sagnik Advanced Graphics Engine**: free live wallpapers for Windows 10 and 11. They move, and they stay light on your PC.

**Website: [sage.sagniknath.in](https://sage.sagniknath.in)**

![Six of the wallpapers with their clocks, calendars, tasks and timers](docs/demo.webp)

SAGE does not play a video on your desktop. Your graphics card draws every picture live, behind your desktop icons.

- **Light on memory.** SAGE uses about 55 to 115 MB while a wallpaper runs, widgets included. That is about as much as one
  browser tab. We measured this on Windows 11 with a 1920 x 1080 screen, so your number can be a little different.
- **Small download.** The installer is 10 MB.
- **Made for slower PCs too.** If your PC cannot keep up, SAGE makes the picture a little simpler by itself.
- **It rests when you don't see it.** SAGE stops drawing when windows cover the desktop, when the PC is locked, and when the
  screen is off.
- **100 wallpapers with matching widgets.** Clock, calendar, notes, tasks, focus timer and more, 14 for every wallpaper.
- **Free and open.** No account, no ads, no tracking. Read our [privacy policy](PRIVACY.md).

![The gallery](docs/gallery.png)

## Install

1. Download `SAGE-<version>.msi` from the [latest release](https://github.com/sagnikvolt/SAGE/releases/latest).
2. Open the file. You do not need to be an administrator.
3. SAGE opens when it is ready. Click a wallpaper you like.

Windows may say "Windows protected your PC". It says this because the file is not signed. A signature proves who made a
program, and it usually costs money. If you downloaded SAGE from this page, click **More info**, then **Run anyway**.

**To update**, install the newer version over the old one. Your settings stay.
**To remove it**, open Windows Settings > Apps, find SAGE and choose Uninstall.

## Use

Click a wallpaper, and it is on your desktop. You can close the SAGE window after that. The wallpaper keeps running.

**Wallpapers**
- The best looking ones come first. Three AI judges voted for the order.
- Choose a group such as Nature or Space, and click the heart on your favourites.
- 40 wallpapers are ready at once. The other 60 have a small arrow: click one, and SAGE downloads its picture (about 0.7 MB).
  "Download all" on the Updates page gets all of them (41 MB).
- "Day & night" picks for you: bright in the day, warm in the evening, dark and calm at night.
- Each card shows how much power its wallpaper needs.

**Widgets**
- There are 14: clock, PC usage, battery, date, calendar, notes, tasks, timer, countdown, world clock, moon, year, water and a
  daily line. Click one to show it.
- Every wallpaper has its own style for them. You can also choose from eight looks, nine colours and 21 more clocks.
- Drag a widget on the preview to move it. Pull its corner to make it bigger or smaller. "Undo" goes one step back, and
  "Reset layout" puts everything back in its place.
- You can tick tasks, start the timer and count glasses of water right on the desktop.
- "PC usage" shows what SAGE itself uses, not the whole PC.

**Updates**
- SAGE looks for a new version once a day and tells you. You decide when to download it. You can switch the daily look off.
- If you got SAGE from the Microsoft Store, the Store updates it for you.

**Good to know**
- SAGE never changes your normal wallpaper. Turn SAGE off, and your own wallpaper is back.
- Click the SAGE icon near the Windows clock to open the window. Right-click it for a quick menu.
- If a wallpaper ever stands still, use "Reset" in Settings. Your widgets and notes stay.
- With the keyboard: Tab or the arrow keys move, Enter chooses, Esc closes.
- Your notes and tasks stay on your PC, in the file `sage.desk`. It is beside the program, or in the app's data
  folder if you use the Store version. Settings are in `sage.ini`, downloaded
  pictures in the folder `paintings`, and drawing errors in `sage.log`.

## Why Rust and HLSL?

People often ask this, because there are more popular languages. The short answer: a wallpaper runs all day, so it must be
small, fast and steady. Rust and HLSL fit that job well.

SAGE has two kinds of code, because a PC has two kinds of "brain":

| | Who runs it | What it does in SAGE | Language |
|---|---|---|---|
| **The program** | The processor (CPU). It is good at making decisions, one after another. | The window, buttons, settings, notes, updates | Rust |
| **The pictures** | The graphics card (GPU). It is good at doing the same small sum for millions of dots at once. | Rain, petals, light, water, moving cats | HLSL |

Think of a theatre. Rust is the stage manager, who decides what happens and when. HLSL is the painter, who paints the whole
stage again for every frame, normally 24 times a second.

### Why Rust for the program

- **It uses little memory.** Rust becomes a normal Windows program. It does not bring a browser or a big helper program along.
- **It has no surprise pauses.** Some languages stop now and then to clean up memory. This is called garbage collection. In
  Rust the clean-up is planned when the program is built, so it does not happen in the middle of an animation.
- **It finds many mistakes early.** In older languages a program can use memory that it has already given back. That can crash
  it or open a security hole. Rust's compiler, the tool that builds the program, refuses most code like that.
- **It works directly with Windows.** Microsoft makes an official [Rust library for Windows](https://github.com/microsoft/windows-rs),
  and SAGE uses it.

Other languages are good too. We just needed something different:

| Language | What it is great at | Why we did not choose it here |
|---|---|---|
| **C++** | Just as fast and small. Most big games use it. | It leaves more memory mistakes for the programmer to find. |
| **C#** | Quick and comfortable for Windows apps. | It usually needs the .NET runtime, and it uses garbage collection. |
| **JavaScript with Electron** | One app for every system, made like a website. | Every app brings a whole browser along. That alone can use more memory than all of SAGE. |
| **Python** | Easy to learn, and great for AI and data. | It is much slower for work that repeats all day. We do use it for small tools that build SAGE. |
| **Go** | Simple and strong for servers. | It uses garbage collection, and has fewer tools for Windows graphics. |

### Why HLSL for the pictures

A program for the graphics card is called a **shader**. Normal languages such as Python or JavaScript do not run there
directly, so shaders have their own languages.

HLSL is Microsoft's shader language. It belongs to Direct3D, the part of Windows that draws games. That gives us three things:

- **Nothing extra to install.** Direct3D is already in Windows 10 and 11.
- **No translator in between.** Most other shader languages must first be turned into something Direct3D understands.
- **A quick start.** Our shaders are prepared when we build SAGE, not on your PC, so the app does not need to carry a shader
  compiler.

| Shader language | Made for | Why we did not choose it here |
|---|---|---|
| **GLSL** | OpenGL and Vulkan, on many systems | On Windows we would depend more on how good each graphics driver is. |
| **WGSL** | WebGPU, the new way to draw in browsers | A desktop app needs one more layer in between. For a website it is a very good choice. |
| **Slang** | Big projects that must run on many systems | It is modern and close to HLSL. But SAGE runs only on Windows, so its main strength would not help us. |
| **Metal** | Apple devices | It does not run on Windows. |

### What is not perfect

Every choice has a price, and we want to be honest about ours:

- SAGE runs only on Windows. HLSL and Direct3D are a big reason for that. A Mac or Linux version would need new drawing code.
- Rust takes longer to learn, and building SAGE takes longer than in some other languages.
- Rust cannot check everything. When SAGE talks to Windows, that code is marked `unsafe`, which means that we must check it
  ourselves.
- A language does not make a program light by itself. Much of the saving comes from how SAGE works: it draws only when you can
  see it, and only as many frames as it needs.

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
- `src/scenes.hlsl`, `src/interface.hlsl`, `src/widgets.hlsl`: the pictures, the app's window and the widgets, drawn by the graphics card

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
