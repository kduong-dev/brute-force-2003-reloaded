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
`main` ignoring the `AppExit`'s code left the process exiting 0. (`main` passes it on since #1062:
an error that still panics in that thread now ends the process with exit code 1.)

## What Reloaded does now

`play_gpu_failure::plugin` adds one `Startup` system, `install`: once `RenderPlugin::finish` has
put `RenderDevice` in the main world and before the first frame's render work, it installs on
the wgpu device (through `RenderDevice::wgpu_device`):

* **`Device::on_uncaptured_error`**: an out-of-memory error calls `fail(Failure::OutOfMemory, ..)`
  with the error's words and its sources' after them. wgpu 24 reports it in two ways: a bare
  `Error::OutOfMemory` (`create_command_encoder` returns one), and a `Validation` error whose
  source chain holds wgpu-core's `DeviceError::OutOfMemory`, because the failing calls wrap it in
  transparent variants (`CreateBufferError::Device`, `CreateTextureError::Device`,
  `QueueWriteError::Queue`, `QueueSubmitError::Queue`) whose `source()` skips it. Reloaded matches
  the bare arm, and also walks the source chain for the words "Not enough memory left."
  (`is_out_of_memory`). For a validation error the log line starts from its source, not wgpu's
  whole "Validation Error" text (`describe`). Any other uncaptured error still panics with
  wgpu's own words ("wgpu error: {err}\n", wgpu 24's `default_error_handler`): a validation or
  internal error is a bug to see, not this ticket's case;
* **`Device::set_device_lost_callback`**: a lost device calls `fail(Failure::Lost, &message)`,
  except `DeviceLostReason::Destroyed`. wgpu 24 reports `Destroyed` only after an explicit
  `Device::destroy()`, which Bevy 0.16 never calls: dropping the device calls no callback, so a
  normal quit is not a failure.

`fail` is what the player meets:

* **the log** names the failure: `graphics: out of memory: <detail>` or
  `graphics: device lost: <message>`, on standard error, which is the console in a debug build
  and `logs\latest.log` in a release build (`play_release.rs` `start_log`), and flushed before
  the exit;
* **a native message box** (user32 `MessageBoxW`, `MB_OK | MB_ICONERROR | MB_SETFOREGROUND |
  MB_TOPMOST`, no owner window since the handler may run on the render thread), in Reloaded's
  own words (#845), with a sentence naming the log (`release::said_where`, #833), and not shown
  in a private run (`play_settings::private_run`: `BF_BACKGROUND`, `BF_CAPTURE` or a `BF_TEST_*`
  hook writes the log line and exits with code 1, no box: #762's rule):
  * out of memory: "Brute Force Reloaded ran out of graphics memory and has to close. / This
    graphics card does not have enough memory for this level. / Try a graphics card with more
    memory, or close other programs that use the graphics card, then start Reloaded again.";
  * lost: "Brute Force Reloaded lost its graphics device and has to close. / The graphics driver
    may have reset, or the graphics card was removed or ran out of memory. / Update the graphics
    driver, close other programs that use the graphics card, then start Reloaded again.";
* **exit code 1** (`EXIT_CODE`, Reloaded's own choice, the code a failed console run exits with),
  through `std::process::exit` right after the player presses OK. The process is stopped whole,
  whichever thread met the failure; the device can't be used after it.

`fail` runs once: a once-guard (`FAILED`) makes a second failure on another thread wait instead
of showing a second box.

The handlers are always installed. `BF_TEST_GPU_OOM=1` is the one test hook: after `Startup`,
`install` allocates one 512 GiB buffer, which the driver refuses at once on Vulkan, so the failure
can be checked on a PC that has enough memory. (Vulkan only: DX12 caps a buffer at 2 GiB, so there the request itself panics in wgpu's validation with exit code 101 before the handler sees an out-of-memory error). On other platforms than Windows the log line and
the exit code are the same; the message box is Windows' alone (as the game is, for now).

## What is not covered

* `SurfaceError::OutOfMemory` and `SurfaceError::Lost` from `get_current_texture`: Bevy panics on
  those itself.
* An out-of-memory failure before `Startup`, before the handlers are installed.

## The video memory

The tester measured the peak GPU memory (dedicated plus shared, Windows' GPU Process Memory
counters, about 40 s into each map, on an RTX 3080). `sdm_e34` is far from the biggest map, and
not every map was measured:

| Map | Peak |
|---|---|
| m05_c | 616 MB |
| sdm_e34 | 620 MB |
| e01 | 623 MB |
| tutorial | 646 MB |
| m02_c | 664 MB |
| e05 | 670 MB |
| e40 | 686 MB |
| m09_a | 824 MB |
| m09_c | 900 MB |
| m14_c | 903 MB |
| m14_b | 908 MB |
| m09_b | 931 MB |
| m04_c | 954 MB |

The player's README (`tools/package/README.txt`, "What you need") and the root README's Download
section give **2 GB of video memory recommended**: the largest levels measured use about 950 MB,
so a 1 GB card has almost no headroom. 1 GB is an estimate as the minimum. A 511 MB adapter ran
out of memory.

## How it was checked

#845's branch (a fresh clone, no `Brute Force/`, no `decompiled/`; GNU toolchain, target folder
`C:/Users/Kevin/.cargo/target/bf_freebuff`), round 2:

* `cargo build --bins`: no warnings. `cargo test --lib`: 291 passed, 2 ignored; `cargo test --bin
  bf_play`: 1,689 passed, 1 ignored. `gpu_failure::tests` build the error as wgpu 24 really reports
  it (a `Validation` error whose source chain holds `CreateBufferError::Device(DeviceError::OutOfMemory)`),
  assert that `is_out_of_memory` catches it and not a validation error without it, and that
  `describe` leaves out the "Validation Error" text.
* `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_SAVES_DIR=<scratch> BF_DATA_DIR=<game data>
  BF_MAP=sdm_e34 BF_TEST_GPU_OOM=1 bf_play.exe`: the `graphics: out of memory: In
  Device::create_buffer, label = 'BF_TEST_GPU_OOM': Not enough memory left.` line, exit code 1, no
  message box (a private run). The 512 GiB allocation is refused at once on Vulkan (RTX 3080).
* `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_SAVES_DIR=<scratch> BF_DATA_DIR=<game data>
  BF_MAP=sdm_e34 BF_CAPTURE=<scratch> BF_CAPTURE_FRAMES=20 bf_play.exe`: exit code 0, no
  `graphics:` line.

Not checked here:

* the message box on a real out-of-memory adapter, and the device-lost callback on hardware.
