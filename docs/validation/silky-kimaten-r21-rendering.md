# Dynamic CG canvas investigations

The R21 fixed-clock probes used the same prepared PSB, main track, h00
overlay and 1280 × 720 canvas in the Windows reference driver and the
CrySirror WGPU renderer. The capture plan includes 0, 1 and 30 updates.
Private traces record the model, plan and executable digests. The figures
below are full-canvas results at update 30 (500 ms).

| Model and revision | RGB MAE (byte) | RGB max | Pixels with a channel delta > 16 | Extra / missing covered pixels | Alpha MAE |
| --- | ---: | ---: | ---: | ---: | ---: |
| HG010500_0, R20 | 153.4913 | 255 | 749378 | 124314 / 0 | 34.3968 |
| Same, destination color dodge | 16.8759 | 255 | 116968 | 72438 / 0 | 20.0404 |
| Same, overlay and composite stencil repair | 1.8232 | 206 | 29083 | 0 / 0 | 0 |
| HG010200_0, dodge only | 17.3034 | 249 | 194358 | 74295 / 0 | 20.5569 |
| Same, hard light and composite stencil repair | 5.1920 | 243 | 50424 | 0 / 0 | 0 |

The first model uses native draw 222 to sample the atlas rectangle of a
zero-opacity crop sprite during stencil generation. Its UV bounds match the
source at key [0,11] on all four coordinates. The type-12 owner at [0,4]
previously resolved to an empty source list. Retaining its emitted type-0
geometry for the mask pass restores coverage while its color draw remains
hidden. The synthetic regression failed with an empty list before the fix.

Native draw state and geometry match three destination operations. For
modulated source S and canvas D, `0x105` computes a channel-wise color dodge.
`0x102` uses twice the product for D below 0.5 and twice the complementary
product subtracted from one above it. `0x103` uses the same two expressions
with S as the selector. The 0x10 gain applies before the equation. The shader
interpolates with texture alpha, vertex alpha and optional mask coverage.
The output stage replaces RGB and retains destination alpha. The real WGPU
test covers consecutive destination reads, a fractional mask and different
selector outcomes in different channels. Windows Vulkan adapter was an
NVIDIA GeForce RTX 4060 Laptop GPU, driver 591.74.

A fixed-blink standing model was replayed against R20's original test plan.
The 23 half-blink samples and 482 measured action-switch samples had zero
variable differences. The maximum eye-region RGB delta was 6 and 5
respectively, identical to the archived R20 comparisons.

## Grid-sampled destination

All 64 installed models authoring 0x11c supply a grid density of 52.
Native draws in HG010500_0 and HG010200_0 sample a clipped, texture-backed
copy of the previous target. Its origin is rounded down to the global cell
grid. A 1280-pixel canvas and density 52 produce 25-pixel cells at player
scales 0.5, 1 and 1.5. A separate 640-pixel target produces 13-pixel cells.
Isolated driver probes at densities 64, 78, 80 and 100 yield 20, 17, 16
and 13 pixels respectively. This matches the ceiling of target width
divided by density. Initial readbacks at three densities selected texel
`cell_start + floor(cell_width/2)` before source and mask coverage. One
cropped destination in the first case was 175 × 175. Further readback
identified a point-sampling exception in odd-sized cells.

For HG010800_0 at update zero, draw 328 copied the preceding canvas rectangle
(900,350)–(1200,600) byte for byte into a 300 × 250 destination texture.
Draw 360 evaluated a 12 × 10 grid. Replaying its pixel shader on the same RTX
4060 with a diagnostic texture encoding integer texel coordinates selected
local texel (213,162) for the cell (1100,500)–(1125,525). The integer-center
implementation selects (212,162). The prior canvas RGB values were
(254,186,185) and (255,208,207) respectively. All 625 pixels after draw 360
equal the former RGB. The geometry matched within 0.00006 pixels.

Across the entire draw, 33,841 pixels changed. With the shader-selected
texels, every output was within one RGB level of the line segment between
its prior color and the sampled color, allowing independent source/mask
coverage. The fixed center left 1,461 pixels outside that tolerance. In a
separate numeric ramp with 84 grid/width combinations, 53 of 1,521 sampled
axis positions selected the adjacent texel. The differing cell is explained
for this draw. Interpolation weights and every large residual in the corpus
have not been independently validated by that test.

The WGPU regression deliberately draws a two-column-wide part whose grid
centers lie outside its geometry. Both CPU and GPU reproduce those
backdrop samples. On the two unmodified CG models the first-frame maximum
RGB errors are 6 and 7. At 500 ms they remain 206 and 121, with no extra
or missing alpha coverage. Disabling secondary physics in **both** probes
for an isolated experiment on HG010500_0 reduces the 500 ms maximum to
6. The fixed-clock native geometry comparison then finds no measurable
displacement at the matched shared vertices. With normal physics, ten
matched draw groups exceed one pixel and the worst displacement is
74.09 pixels. Secondary motion and full game playback remain open.

## Authored physics units

Independent SDK gains isolate the large 500 ms discrepancy in HG010500_0
to the hair controller. The model has metadata scale 1.9656. Two copies in a
controlled driver experiment used the original scale and unit scale. Both
received the same 8 initialization updates followed by three groups of 30
updates with translations. Dividing input displacement by 1.9656 on the
unit-scale copy reproduces reference hair, bust and parts outputs within
0.000052, 0.000013 and 0.000018 respectively. Dividing output gain in a
separate hair trial leaves discrepancies up to 13.54.

The shared solver now converts the combined attachment and player translation
to authored physics units before integrating. At 500 ms, HG010200_0 has
RGB MAE 0.310, maximum 7 and no missing or extra coverage. HG010500_0
has MAE 0.476, maximum 204 and 4004 pixels with a channel difference over
16. The queried front hair control outputs agree within 0.00005 in the
measured samples. The worst matched geometry discrepancy is still 38.57
pixels. A correct solver output alone does not establish correct motion
deformation or final rendering.

## Deformation and atlas coordinates

In an isolated fixed-clock experiment, all twelve hair controller outputs
were set to zero and then driven one at a time to 10. Only `hair_LR`
produced the large geometry discrepancy. Both players reported the same
value. The affected child combinator's five 32-float samples use absolute
Bezier coordinates, including an identity neutral sample. Adding a unit
grid on child routing had interpreted the other samples as displacements.
The corrected decoder recognizes the absolute neutral lattice. A synthetic
test includes both absolute and displacement encodings.

The single-variable maximum error fell from 228 to 6. On the **unmodified**
HG010500_0, the 500 ms maximum fell from 204 to 6, RGB MAE 0.2920, no
pixels above 16 and exact coverage. These measurements cover that sample.

The alternate HG010200_0 atlas stores a 1280 × 720 icon with resolution
0.5. Native draws use 640 × 360 atlas texels but retain its 1280 × 720
model-space extent. Before separating those spaces, CS covered only
190944 pixels versus the native driver's 843520 at 500 ms. After the
correction the alpha masks coincide, RGB MAE is 0.3321 and maximum RGB
error is 13. The same separation applies to a texture-backed deformation
domain. Other alternate model and loop samples require independent review.

## Weighted loop restart

The resource sweep samples entry, both sides of the first loop boundary and
a main/difference switch. At tick 51, HG010300_0 had a transient pose with
RGB MAE 31.06. A single-variable fixture moved the event to tick 39 by
changing the authored loop end. Direct, unweighted playback did not produce
the same pose.

The driver tests the rounded sum of the current cursor and the update delta
for a crossing. It then subtracts the distance to the boundary from the
original delta. Two updates can therefore end at the same millisecond and
produce different signed residuals. The three schedules below sample the
original driver at 650 ms after twelve 50 ms steps.

| Previous update (ms) | Last interval (ms) | Residual (ticks) | Eased pose |
| ---: | ---: | ---: | --- |
| 602 | 48 | -0.0000011921 | Endpoint |
| 614 | 36 | 0 | Numeric |
| 601 | 49 | +0.0000011921 | Numeric |

A negative residual with a fractional power has no real-valued result.
The native parameterized frame list then selects its first frame; the raw
mesh combinator selects its last lattice. Linear keys can extrapolate by a
small signed amount. Integral powers remained numeric in driver probes.
At a type-0 square-to-disc clamp, a noncentral second axis participates
in the undefined sample. Centered input bypasses that conversion. The
engine carries the endpoint choice in the draw state and keeps public
numeric queries finite.

In HG010700_2, disabling only the body clamp in a private copy removed the
large tick-60 discrepancy. The original pair's native draw was byte-identical
to directly setting both axes to +30 with that clamp disabled. With the
correct order of operations on the unmodified original, the 60th update
has RGB MAE 0.194 (standard) and 0.223 (alternate), down from 10.985 and
10.020. A separate native cursor witness tested a key one tick after wrapping:
at 750 ms the default 60 Hz integer-ms schedule had not reached the key;
a schedule of 50 ms steps had. This fixes HG010800_1 at update 45 (RGB
MAE 3.007 to 0.299).

All 72 original resources were rechecked across 648 samples after the fix;
the highest single full-canvas RGB MAE is 0.402. Local maxima, facial
controller queries, actual device audio and continuous game-window timing
have separate checks. The 52 fixed-clock R20 standing frames remained
byte-identical to the R20 player in the same four recorded plans.

## Facial graph endpoints

HG010800_0 drives two eyebrow-style graph controllers for special eye and
mouth expressions. The authored node joins frames 0, 6, 11, 16, 21 and 26.
Both drivers reached 6.005518 at update 139. At update 140 the native driver
published the requested endpoint 0, while CS previously stopped at 6. A
controlled driver copy changed only the eye destination to 16; the two
published values then became 16 and 0 at that same update. The graph route
now records a final zero-cost move when its last traveled segment ends on
another numerical member of the requested node.

All 214 queried updates agree on the standard HG010800_0 and all 214 on
the alternate. The corpus comparison found no action, weight or public
variable discrepancies across 648 samples, and the 52 fixed-clock R20
standing frames still match R20 byte for byte.

## Empty inclusion masks and A8 material

Two localized first-expression errors in HG010200_2 occupied the iris
rectangles. Native draw 833 bound a 1280 × 720 mask with green-channel
coverage zero throughout the inspected left-eye region. The active type-12
inclusion owner had zero contributors. A source list of length zero had
previously fallen through to unmasked color drawing. The bridge now emits
the visible iris geometry with an explicit empty mask draw. Inside and
outside sampling are separately exercised on real GPU stencil and
fractional paths. On unmodified HG010200_2, maximum RGB error across the
nine samples decreased from 255 to 17 and worst RGB MAE to 0.327.

The render-ready A8 material uses the vertex RGB by itself and texture
alpha for coverage. Draws 953 and 1021 of HG011700_1 used the corresponding
shader branch and an A8 texture. After correcting the material the worst
RGB MAE across nine samples is 0.196 and at most 31 pixels differ by
more than 16 in any channel. The maximum channel discrepancy is 44.
