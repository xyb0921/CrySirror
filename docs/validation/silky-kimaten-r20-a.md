# Kimagure Temptation R20-A on Windows

## Source and runtime

The integration starts at upstream commit `78094f5c603e48da9d38e37fbff9de5e7e74601e`.
Its implementation commit `d521553f37f17f0024f6c2ce6f997a26733a5ed1` has that
single parent. The feature source was the delta from `83ddbe5a` to
`1699b313` (the [R19 baseline](silky-kimaten-r19-2026-12-01.md)).
The Silky, E-mote codec, Puppet and Eluna crate trees match R19. The diff
against upstream contains no changes in the KiriKiri, TJS2 or Runtime
crates. The existing Launcher registrations and detection paths stay in place.

The desktop Puppet renderer owns its pipelines and scratch targets.
The integration adds continuous clipping, destination reads for Darken,
and separate stored-channel and linear-light resolve paths. Existing
serialized frames select linear light and the 0.5 stencil threshold.
The shared software mesh snapshot supports the unmasked colour path.
It explicitly rejects stencil inputs. Silky submits masked frames to the
production GPU renderer through `HostServices::present_puppet_frame`.

The upstream API generator produced fingerprint `cc9787d1597f620e`.
Two generations produced identical Markdown, JSON and TypeScript files.
The TypeScript Git blob matches the upstream version. The
[API change record](../api/CHANGES.md) documents the new profile fields
and the existing ExHibit entries included by regeneration.

## Render coverage

The release Silky suite ran all 29 tests, including 48 models × 180
actions with local fixtures enabled. The matrix evaluates every model/action
combination and checks geometry, resource binding and action history.
Other tests cover eye meshes, pose publication, secondary motion and
long-frame progression. The four Python tests for the differential tools
also passed.

On an NVIDIA GeForce RTX 4060 Laptop GPU, Vulkan, driver 591.74
(Windows 32.0.15.9174), the same unmasked 16 × 16 frame was submitted
to the CPU snapshot and the production GPU. It includes overbright vertex
colour, a translucent Darken pass and a non-white texture. Across all
256 pixels, per-channel maximum absolute RGBA errors were `[0,1,0,0]`
in linear mode and `[0,0,0,0]` in stored mode. Separate GPU fixtures
exercise fractional clipping, reuse across mask sets, destination
sampling, AlphaOver255, frame history and the legacy JSON defaults.

A historical R19 canvas test process exited with Windows access violation
`0xC0000005` at the eighteenth test (same-sized snapshots). In this run
the retained R19 executable passed that case individually and passed its
original 20-test serial order using Windows Arial. On upstream the frame
bakes four times across removal and re-insertion. R19's extra KiriKiri
history retained the removed snapshots and expected two bakes. The old
cache-count assertion fails reproducibly on this candidate. The two
independent colours, cleared frame and restored frame match. The
integration regression checks those pixels while keeping upstream eviction.

The final strict-font canvas test blob was
`74826969868049397d257308b66b4d28e7b47ca5`. Its two full serial runs
and one two-thread run passed all 20 cases each. The isolated eighteenth
case, three rounds in varied order of the three portrait fixtures, and five
frame-history runs also passed. That gives 75 test executions in 18 processes.
All 75 logged the hardware adapter. The Windows Arial fallback also passed
in a separate run, and an explicitly missing font produced exit code 101.
The historical access violation was not reproduced in these runs.

## Shared suites and controls

| Release target | Result on the integration |
| --- | --- |
| Shared API documentation | 8 passed, including regeneration, fingerprint and TypeScript compatibility. |
| Puppet and Eluna library and selected integration targets | 35 passed, one external fixture ignored. |
| E-mote codec library | 124 passed, 2 failed. Upstream and R19 reproduce the identical timeline and UV assertion differences. |
| Shared Image library | 253 passed, 3 ignored. The separate effects integration target fails to compile on both baselines because two initializers omit `ImageTransition.rule_table`. |
| ARC image targets | `images_a` 24 passed / 2 ignored, `images_b` 47 passed / 3 ignored, `image_dispatch` 2 passed. |
| VFX and RFVP | VFX library/core/falling-atlas 47 passed, RFVP library 6 passed. The release check including CatSystem2 with the production `runtime` feature passed. |
| Project Python tests on Windows | 157 passed, 2 errors, one optional schema check skipped. The same two errors occurred on upstream with the same Python 3.12 environment. Resolving the test symlink raised WinError 123, and the VFX validator rejected fields in its fixture. |

The upstream Scene suite reproduces the menu/journal assertion. The
upstream and integration canvas-subtree targets also both reject the
test's expectation that `copy(100)` should error. R19 had different tests
for that behavior via its historical KiriKiri branch. The shared API
integration retains the upstream canvas behavior and test.

## Desktop build and installed-game entry

A clean Git archive of the implementation commit, a new Cargo target and the
checked-in lockfile produced the x86_64-pc-windows-msvc desktop player with
Rust 1.100.0. The command was
`cargo build --release --locked -p crysirror-desktop --bin crysirror`.
Release LTO was disabled and codegen-units set to 16, matching the R19
acceptance build profile. The executable is 265,969,664 bytes with SHA-256
`c678bee2971dbebc75ef4a67a3dfa543cb79e36199842189445d9dd60d96daa5`.
The same binary detected synthetic Ren'Py and ExHibit installations through
`play --detect-only`, selecting their existing adapter IDs and the expected
800 × 600 and 640 × 480 canvases.

The five ordinary `play` replays selected the installed Japanese patch EXE
with separate, restored copies of R19 state. All five matched the expected
native state. Compared with the original R19 acceptance images on the same
1280 × 720 grid, mean absolute RGB differences (8-bit units) were:

| Checkpoint | Mean absolute RGB difference |
| --- | ---: |
| Title | 0 |
| Corridor slot 001, dialogue 82 | 0.145609 |
| Blue outfit, first expression, action 008 | 0.243126 |
| Blue outfit, first expression, action 164 | 0.328234 |
| Gallery, first group, second image | 0 |

A second reference was the previous clean R19 build's captures. Its title,
corridor, action 008 and gallery matched the candidate byte-for-byte in RGB;
action 164 had mean absolute difference 0.055066. In a new run of the
accepted R19 executable, the corridor and action 008 also varied relative
to its acceptance images. These checkpoint comparisons do not establish
per-update animation parity.

All 261 full gallery images from the integrated player matched independent
RGB decodes of the installed AKBs. The final state selected image index
260 with all 261 seen. Fourteen additional checks passed across opening
cards, dialogue 141, the first room menu, slot 008 across restart, settings
write/reopen/reset, quick save/load, history replay, and an original-format
103-byte apartment slot written and loaded in a fresh process. On that slot
the fixed fields matched the original sample.

The windowed player ran 1,100 frames without the headless or no-audio
flags, showed a 1280 × 720 client on the NVIDIA adapter and exited normally.
A quick save written by that process confirmed restoration of dialogue 141.
The terminal window capture and the earlier offscreen slot-008 checkpoint
were taken at different points of the replay.

The Siglus E-mote selection passed 13 default tests. Two additional opt-in
tests ran on explicitly supplied local inputs: field inventory on a Kimaten
model, and a 1024 × 1024 GPU snapshot with 21 visible sprites on a second
title. That snapshot had the same PNG digest on R19 and this integration.
The two named-title tests requiring other specific PSBs were not exercised.
CatSystem2's test-only initializer lacking `pointer_glide`, and its 25
compile diagnostics when built without the production runtime feature,
were reproduced on the pinned upstream.

The first short window run did not intercept a WASAPI session for its PID.
A longer, 4,200-frame repeat recorded the candidate process's output session:
all 45 meter samples were positive and the maximum was 0.65. This verifies
audio signal delivery on this Windows host. Listening quality was not graded.

These results satisfy the independent-integration and R19 regression gate.
Original-window animation timing, continuous eye motion and full standing
portrait parity have a separate acceptance scope in R20-B.
