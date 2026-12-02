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
divided by density. Draw readback at three densities selects texel
`cell_start + floor(cell_width/2)` before source and mask coverage. One
cropped destination in the first case was 175 × 175.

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

The full resource sweep samples entry, the two sides of the first loop
boundary and a subsequent main/difference switch. In HG010300_0 the native
driver draws a distinct pose at the exact update that wraps from tick 51
to zero. Ordinary unweighted playback does not show this behavior.

A local single-variable driver fixture reproduces the same event at tick
39 after changing the authored loop end. Without playing the timeline the
same clock does not induce the event. Positive and negative easing with a
positive target duration reproduce it. A linear key, or a zero-duration
initial key, does not. Changing the two authored values, including making
both zero, does not remove it.

The frame list and raw mesh combinator sample different endpoints for this
one draw. Independently controlling head and body variables distinguishes
the last mesh lattice from the first layer frame. The implementation carries
this state through draw evaluation without altering numeric SDK queries or
the following transition. At tick 51 HG010300_0 drops from RGB MAE 31.06
to 0.27; HG011000_0 drops from 20.64 to 0.38. A remaining combined body UD
and LR case in HG010700_2 still differs substantially at tick 60, despite
agreement when either track variable is tested by itself.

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
