# CPS Tester

A tiny CPS test and drag click counter for Windows and Linux. It's a cut down version of my
[Drag Trainer](https://github.com/urmamge/drag-trainer), for when you just want a small window
to click in.

Pick a time from 0.5 to 15 seconds and start clicking, the first click starts the timer. When
it's done, stop for a moment and click again to start again.

Drag test shows how many clicks you got in each drag, with your average and best. Clicks within
100ms of each other count as one drag.

The button on the right switches between left and right click. Scores aren't saved anywhere, so
they're gone when you switch something or close it.

## Building

On Linux, `scripts/install-linux.sh` builds it and adds it to the app menu (needs Rust).

On Windows, run `cargo build --release` and you get `target/release/cps-tester.exe`. The icon
needs `windres`, set `WINDRES` if it isn't on your PATH.

The font is Noto Sans, under the [SIL Open Font License](assets/OFL.txt).
