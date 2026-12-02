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

Whole-scene color parity and the ordinary game playback path are still open.
Native traces also show a separate grid-sampled canvas operation at 0x10c.
