# When the graphics device runs out of memory or is lost (#845)

`src/bin/play_gpu_failure.rs` (the device's handlers, the message box, the exit code),
`src/bin/play_release.rs` (the log the error's line goes to in a release build) and
`tools/package/README.txt` and the root README (the minimum video memory).

## What happened before (#845)

A run whose graphics adapter ran out of memory closed without a word. The v0.1.0 Windows Sandbox
check showed it (2026-12-19): with the Sandbox's vGPU off, the adapter is "Microsoft Basic Render
Driver" (dxdiag: 511 MB of display memory), and there every level (`sdm_e34`, the tutorial,
`sdm_e01`, `mp1`) ended within about 5.6 s: 25 to 27 wgpu panics, all "Not enough memory left",
first in `bevy_render::mesh::allocator::allocate_and_free_meshes`, then in texture uploads and
buffer allocations; exit code 0, the window gone, nothing shown to the player; only
`logs\latest.log` said why. The title screen worked on the same adapter. On the product owner's
RTX 3080, `sdm_e34` peaked at about 439 MB of dedicated plus 190 MB of shared GPU memory (about
630 MB together); the run with the vGPU on played every level. The game itself has no such case
(the Xbox had fixed memory): this is Reloaded's own.

Why it was silent: wgpu 24 reports out of memory as an uncaptured device error, and wgpu's own
default handler panics ("wgpu error: ... Not enough memory left.") in the render thread; Bevy's
pipelined rendering sees that thread gone and asks for an error exit (`AppExit::error`), and
`main` ignoring the `AppExit`'s code left the process exiting 0.

## What Reloaded does now

`play_gpu_failure::plugin` adds one `Startup` system, `install`: once `RenderPlugin::finish` has
put `RenderDevice` in the main world and before the first frame's render work, it installs on
the wgpu device (through `RenderDevice::wgpu_device`):

* **`Device::on_uncaptured_error`**: an `OutOfMemory` error calls `fail(Failure::OutOfMemory, ..)`
  with the error's words and its sources' after them ("Out of Memory: Not enough memory left.").
  Any other uncaptured error still panics with wgpu's own words ("wgpu error: {err}\n", wgpu 24's
  `default_error_handler`): a validation or internal error is a bug to see, not this ticket's
  case;
* **`Device::set_device_lost_callback`**: a lost device calls `fail(Failure::Lost, &message)`,
  except `DeviceLostReason::Destroyed`, which wgpu reports when the device is let go as the run
  ends: a normal quit is not a failure.

`fail` is what the player meets:

* **the log** names the failure: `graphics: out of memory: <detail>` or
  `graphics: device lost: <message>`, on standard error, which is the console in a debug build
  and `logs\latest.log` in a release build (`play_release.rs` `start_log`), and flushed before
  the exit;
* **a native message box** (user32 `MessageBoxW`, `MB_OK | MB_ICONERROR | MB_SETFOREGROUND |
  MB_TOPMOST`, no owner window since the handler may run on the render thread), in Reloaded's
  own words (#845):
  * out of memory: "Brute Force Reloaded ran out of graphics memory and has to close. / This
    graphics card does not have enough memory for this level. / Try a graphics card with more
    memory, or close other programs that use the graphics card, then start Reloaded again.";
  * lost: "Brute Force Reloaded lost its graphics device and has to close. / The graphics driver
    may have reset, or the graphics card was removed or ran out of memory. / Update the graphics
    driver, close other programs that use the graphics card, then start Reloaded again.";
* **exit code 1** (`EXIT_CODE`, Reloaded's own choice, the code a failed console run exits with),
  through `std::process::exit` right after the player presses OK. The process is stopped whole,
  whichever thread met the failure; the device can't be used after it.

No new `BF_*` hook: the handlers are always installed. On other platforms than Windows the log
line and the exit code are the same; the message box is Windows' alone (as the game is, for
now).

## The minimum video memory

The player's README (`tools/package/README.txt`, "What you need") and the root README's Download
section give **at least 1 GB of video memory**: Reloaded's biggest map (`sdm_e34`) peaked at about
630 MB on the product owner's RTX 3080 (measured 2026-12-19, above), and a 511 MB adapter ran out
of memory. That is the measurement from the ticket's check; the figure was not measured again on
this branch (no game data here).

## How it was checked

#845's branch (a fresh clone, no `Brute Force/`, no `decompiled/`; GNU toolchain, target folder
`C:/Users/Kevin/.cargo/target/bf_freebuff`):

* `cargo build --bins --locked`: no warnings. `Cargo.lock` gains one line: `wgpu` in `bf_viewer`'s
  dependency list (the same 24.0.5 the lock already had).
* `cargo test --locked --lib`: 277 passed, 2 ignored; `cargo test --locked --bin bf_play`: 1,666
  passed, 1 ignored, `gpu_failure::tests`' three among them: the message box's words name the
  failure and what to try, the log's words, and `describe` joining an error and its source
  ("Out of Memory: Not enough memory left.").

Not checked here:

* the message box and the exit code on a real out-of-memory adapter, in Windows Sandbox with the
  vGPU off (the ticket's acceptance check): this branch had no game data and no Sandbox run, so the
  handlers, the box and `std::process::exit` were compiled and unit-tested, not seen.
* the device-lost callback on hardware: no way to force a driver reset here.
