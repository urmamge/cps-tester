# Tests

What the app should do, written as things you'd try. These get run in clean Linux and Windows VMs
before a release. `cargo test` covers the counting and the update checks on their own.

Ids stay the same once they're added, so old reports still line up.

## All cases

| Area | Case | What it checks | Linux | Windows |
|---|---|---|:-:|:-:|
| Starting up | [first-run](#first-run) | Opens small, with nothing else installed | ✓ | ✓ |
| | [icon-and-title](#icon-and-title) | Right name and icon | ✓ | ✓ |
| | [idle-use](#idle-use) | Uses next to nothing while it sits there | ✓ | ✓ |
| | [resize](#resize) | Nothing overlaps when it's made smaller or bigger | ✓ | ✓ |
| | [display-scaling](#display-scaling) | Sharp and the right size at 150% | ✓ | ✓ |
| Timed test | [time-menu](#time-menu) | Every time can be picked | ✓ | ✓ |
| | [menu-click-away](#menu-click-away) | Clicking away closes the menu without starting | ✓ | ✓ |
| | [timed-run](#timed-run) | Counts the clicks and works out the CPS | ✓ | ✓ |
| | [click-past-the-end](#click-past-the-end) | Carrying on past the end doesn't wipe the result | ✓ | ✓ |
| | [click-again](#click-again) | Clicking after a pause starts a new run | ✓ | ✓ |
| | [switch-mid-run](#switch-mid-run) | Changing something mid-run resets it | ✓ | ✓ |
| Drag test | [drag-counts](#drag-counts) | Clicks in each drag, average and best | ✓ | ✓ |
| | [drag-many](#drag-many) | The bars keep to the last 12 drags | ✓ | ✓ |
| | [drag-and-back](#drag-and-back) | Getting back to the CPS test | ✓ | ✓ |
| Mouse buttons | [right-click](#right-click) | Only the chosen button counts | ✓ | ✓ |
| Updates | [update-restart](#update-restart) | Downloads, then restarts into the new version | ✓ | ✓ |
| | [update-next-start](#update-next-start) | An ignored update goes in next time | ✓ | ✓ |
| | [update-bad-file](#update-bad-file) | A changed download isn't installed | ✓ | ✓ |
| | [update-offline](#update-offline) | No internet, no fuss | ✓ | ✓ |
| | [update-read-only](#update-read-only) | Still works from a folder it can't write to | ✓ | ✓ |
| Linux only | [linux-install](#linux-install) | `install.sh` from the download | ✓ | |
| | [linux-x11](#linux-x11) | Works without Wayland | ✓ | |
| | [linux-no-curl](#linux-no-curl) | Works without curl, just no updates | ✓ | |

## Test data

The update cases need a test release: a folder served over http with the same layout as GitHub
(`latest/download/<file>.minisig` and `download/v99.0.0/<file>`), holding a build with version
99.0.0 signed with the release key. Start the app with `CPS_TESTER_RELEASES` set to its address.

A newer version is downloaded next to the app as `<app>.update`.

---

## Starting up

### first-run
**Steps:** open the app on a clean system.

**Expected:** a 300x300 window saying "Left click to start", with the time, Drag test and Left
click buttons. No console window, and nothing missing.

### icon-and-title
**Steps:** look at the title bar, the taskbar and (Windows) the exe in Explorer.

**Expected:** the app's name, with the blue and white mouse icon.

### idle-use
**Steps:** leave it open for a bit, then look at its CPU and memory use.

**Expected:** 0% CPU, and under 50 MB of memory.

### resize
**Steps:** drag the window as small as it goes, then much bigger.

**Expected:** it stops at 280x240, the buttons never overlap and the text stays in the middle.

### display-scaling
**Steps:** set the display to 150% and open it.

**Expected:** everything is bigger and still sharp, and the buttons react where they're drawn.

## Timed test

### time-menu
**Steps:** open the time menu and pick each time in turn.

**Expected:** 0.5, 1, 3, 5, 10 and 15 seconds are there, the current one is highlighted and the
button shows the one that's picked.

### menu-click-away
**Steps:** open the menu, then click on the pad.

**Expected:** the menu closes and no run starts.

### timed-run
**Steps:** pick 1s and click a known number of times inside the second.

**Expected:** the count goes up as you click, then it shows the same number of clicks and the CPS.
The first click counts.

### click-past-the-end
**Steps:** pick 0.5s and keep clicking quickly for 3 seconds.

**Expected:** the result stays up, and "Click again to start again" only shows after the clicking
stops.

### click-again
**Steps:** once "Click again to start again" shows, click the pad.

**Expected:** a new run starts at 1 click.

### switch-mid-run
**Steps:** start a 15s run, then press Left click at the top.

**Expected:** it goes back to the start, now for right clicks.

## Drag test

### drag-counts
**Steps:** press Drag test, then do bursts of 5, 9 and 7 clicks (10ms apart) with half a second
between them.

**Expected:** three bars saying 5, 9 and 7, the 9 in green, "avg 7.0", "best 9" and "3 drags".

On Linux this needs the debounce setting from the readme, or the desktop drops most of the clicks.

### drag-many
**Steps:** do 14 drags.

**Expected:** "14 drags", with bars for the last 12.

### drag-and-back
**Steps:** press CPS test.

**Expected:** back to the timed test with the same time as before. Going to the drag test again
starts from nothing.

## Mouse buttons

### right-click
**Steps:** switch to Right click, then left click and right click the pad in both tests.

**Expected:** only the right clicks count, and no menu pops up.

## Updates

### update-restart
**Steps:** open it with the test release, wait for the line at the bottom and click it.

**Expected:** "Update ready, click to restart" shows within a few seconds. Clicking it closes the
app and opens 99.0.0, and no `.update` files are left. On Windows `.old` goes a couple of seconds
after it opens.

### update-next-start
**Steps:** open it with the test release, wait for the line, close the app and open it again.

**Expected:** 99.0.0 opens.

### update-bad-file
**Steps:** change a byte of the file in the test release, then open the app.

**Expected:** the line never shows, the app stays as it was and nothing is left next to it.

### update-offline
**Steps:** open it with no internet.

**Expected:** it works as normal and doesn't mention updates.

### update-read-only
**Steps:** put the app somewhere you can't write to and open it with the test release.

**Expected:** it works as normal and doesn't mention updates.

## Linux only

### linux-install
**Steps:** unpack `cps-tester-linux-x64.tar.gz` and run `./install.sh`, then open it from the app
menu.

**Expected:** it's in the app menu with its icon, and opens.

### linux-x11
**Steps:** open it with `WAYLAND_DISPLAY` unset.

**Expected:** looks and works the same.

### linux-no-curl
**Steps:** take curl off the PATH and open it with the test release.

**Expected:** it works as normal and doesn't mention updates.
