# Chapter four word layers

The first group 1002 operation in `04_02.MES` loads a 444 × 41 AKB with a
per-pixel alpha channel. It draws instances of that texture over the final
white story card. Its transform origin is (222, 20). There is no glyph
layout or font shaping in this effect.

The original creates an independent MT19937 sequence. One draw selects the
initial phase in a five-entry cycle. Subsequent draws select x and y within
the chosen quadrant, integer degrees from −22 through 21, and a scale of 1
or 1.2. Each new instance starts transparent. Instance i (one-based) takes
max(1, floor(32/i)) steps to reach full opacity. Completed instances retain
their placement and painter order. A separate black layer covers the
accumulated instances during the second half of the 255-step parent task.
The callback owns 255 slots. Parent completion can retire unused slots.

## Render path

The Silky adapter supplies placements and the effect clock. The shared VFX
packer emits one stored-color Puppet mesh for each visible sequence. Scene
clipping, texture sampling, compositing and layer retirement use the ordinary
renderer. `sprite_reveal_trace` accepts a JSON plan, a PNG sprite, a
background PNG and a fresh output directory. The plan specifies an anchor,
placements (position, scale, degrees, start_tick, fade_ticks), and increasing
ticks. It renders each requested state through WGPU.

## Observations and limits

Two independent original-window replays from the R32 terminal saves reached
message 251 without further input. Clicking during the words or using the
right mouse button also ended at 251. Auto-read continued to subsequent
dialogue. A held Ctrl during the effect advanced past the remaining material.

In one original run the first three observed draws had transforms
(146, 70, −12°, 1), (1128, 191, 1°, 1), and (436, 370, 3°, 1.2).
Rotation and scale were identified on separate calibration frames. Held-out
frames used those same transforms. On the first two layers, settled ink
provided a local opacity reference. The original produced 47, 87, 167, 199
and 239 on representative steps of the first ramp and 31, 111 and 191 on
the second. The sequence agrees with integer interpolation using 32 and 16
steps respectively.

The independent GPU replay compared 13 states on the full logical canvas
without registering or translating the images. Three frames were used to
measure placement. Across the ten other frames, mean absolute error on the
0–255 scale stayed below 0.180 over the full canvas and 9.31 over affected
pixels. The native capture traversed a 1920 × 1080 client and a Lanczos
resize to the 1280 × 720 logical canvas. This comparison reproduces measured
post-RNG decisions and timeline states. It does not identify the original
OS seed or measure every later placement.

While the effect is active, the player exposes the selected session seed,
tick, visible draw count and black opacity in its room diagnostics. These
values leave the room state together with the effect.

The synthetic real-device test independently covers sampled source alpha,
vertex alpha, stored-color compositing over transparent and opaque
backgrounds, rotation and repeated publication at a fixed tick. Removing
the layer and publishing a new texture exercises retirement and recreation.
