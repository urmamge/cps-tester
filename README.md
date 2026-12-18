# Click Speed Test

A tiny CPS test and drag click counter for Windows and Linux. It's a cut down version of my
[Drag Trainer](https://github.com/urmamge/drag-trainer), for when you just want a small window
to click in.

Pick a time from 0.5 to 15 seconds and start clicking, the first click starts the timer. When
it's done, stop for a moment and click again to start again.

Drag test shows how many clicks you got in each drag, with your average and best. Clicks within
100ms of each other count as one drag.

The button on the right switches between left and right click. Scores aren't saved anywhere, so
they're gone when you switch something or close it.

## Download

Get it from the [latest release](https://github.com/urmamge/cps-tester/releases/latest):

- Windows: `CPS-Tester.exe`, there's no installer so just run it. Windows might warn you the first
  time because it isn't signed with a paid certificate, click More info then Run anyway.
- Linux: `cps-tester-linux-x64.tar.gz`, unpack it and run `./install.sh` to add it to the app menu.

It checks for a new version when you open it and downloads it in the background. Click the line
that shows up at the bottom to restart into it, or it goes in the next time you open the app.
Updates on Linux need `curl`, which you most likely have already.

## Drag clicking on Linux

Most Linux desktops ignore clicks that come really close together, in case they're from a worn out
mouse button. That also eats drag clicks, in every app. If your drags come out a lot shorter than
they should, put this in `/etc/libinput/local-overrides.quirks` and restart:

    [Drag clicking]
    MatchUdevType=mouse
    ModelBouncingKeys=1

## Building

On Linux, `scripts/install-linux.sh` in a clone of the repo builds and installs it (needs Rust).

On Windows, run `cargo build --release` and you get `target/release/cps-tester.exe`. The icon
needs `windres`, set `WINDRES` if it isn't on your PATH.

The font is Noto Sans, under the [SIL Open Font License](assets/OFL.txt).
