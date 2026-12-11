# Fourth-chapter screen effects

## Accepted Windows build

The user completed manual acceptance of R32-RC1 on Windows. The annotated
`kimaten-r32` and `kimaten-r32-rc1` tags identify commit
`7ab3f2e9be15bfa7cf3591cdda84f589261deb5f`. The desktop executable from
the locked Release build has SHA-256
`7b73ae4c737f8bd1d7118eabbc8e42b5643a2248564120d17bf428d482001a10`.
Both earned histories end on the label-250 message. Their saved cursor
digests are `6f9b0d4102b51951cc5d34996b1e96b4310413f3d15085338704853b29f4621a`
and `8b1d183f6b626e9b9c56d6f7804d5121348f1eeb904249b1a81bfd34b8ee41ad`.

## Original presentation

Both earned histories resume in `04_02.MES` at the label-177 message,
PC `0x13d8f`. Confirming it starts service 29/1001 style 2 at `0x13dfa`.
Style 3 at `0x144cc` upgrades the running effect. Creating style 3 directly
also creates the pulse. Each of the three layers covers 1280 × 720 logical
pixels. The sampling source is the top 720 logical rows of native surface 2.
An independent AKB decode matched all 921,600 RGBA pixels on each of four
observations per history, including the upgraded effect. The two source
members were `BG002_02E.AKB` and `BG002_02.AKB`. The message box and the
effect's own canvas are above this source.

The clock selects a peak of 128, 64 or 24 using the low 32 bits of the
millisecond counter modulo three. The pulse rises by integer interpolation
over 64 steps, holds through step 71, then decays over 64 steps.
Live playback presented sequence indices 1 through 135 before restarting.
In the upgraded mode each draw runs two row copies from the same current
source and advances the shared phase twice. For draw number `n` starting at
zero, logical row `y` starting at zero, the two signed offsets are

```text
-trunc(24 * sin((2*n + 1 +   (y+1)) * 3.141592 / 180))
 trunc(24 * sin((2*n + 2 + 2*(y+1)) * 3.141592 / 180))
```

Each destination is cleared before copying. Uncovered edges stay transparent.
Both copies use opacity `min(n,64)`. The second copy paints first, followed
by the first copy and the black pulse. A fixed-coordinate comparison across
24 OS-scaled original window samples tested all six paint orders and normal
or additive mixing on each copy. With the counters sampled before capture,
this order and stored-channel source-over had mean absolute RGB error 0.60
on the specified background sample grid. Swapping the copies gave 1.07,
and leaving the source untouched gave 11.64. Window capture spans multiple
callbacks. These figures describe final presentation at that sampling
resolution. They do not measure lossless equality of the original GPU surfaces.

The original row-copy callbacks were also run on independent, strided
synthetic BGRA canvases. All 4,320 copied rows across three draws and both
passes matched, including every clipped edge and padding sentinel. The pulse
fixture checked 435 samples at the three possible peaks. The adapter test
compares signed displacement digests extracted from the submitted meshes.

At the held label 186 the original completed 173 wave draws and 346 phase
increments in 2.990 seconds on the observed Windows host. Its save panel
kept the animation running. Auto read and held skip advanced the dialogue.
A regular save contains the style in record 85/0. Loading the saved page
recreated the animation with a fresh sequence. The action at label 245 stops
music on channel zero and releases group 1001; subsequent stable pages have
neither the effect nor the previous music.

## Shared implementation and save boundary

`crysirror_vfx::scanline_copy::pack_rows` packs adjacent rows with identical
integer displacements into clipped quads. The ordinary stored-RGB mesh path
samples the current room source. Changing the background changes both sources
on the next submission. Each layer uses the Scene stored-byte compositor
before dialogue and controls. There is no GPU readback or full-frame texture
upload in the adapter. Removing a layer retires its renderer-owned resources.
Only the native mode belongs in SK02. The host clock, intermediate targets
and wave counters are recreated when loading a waiting page.

## Subsequent presentation

The message at label 250 is stable at PC `0x167fe`. After confirmation the
player first stops inside library function 14, at `LIBLARY.LIB:0x15b0`,
on service 15/5 (channel 0, track 15). Library function 14 passes the
caller's other argument, 64, to service 15/4 at library PC `0x1843`.
The subsequent script call at `04_02.MES:0x16dda` uses service 29/group
1002/operation 1. The
original creates a separate presentation with up to 255 textured sprites,
an independently seeded placement sequence, rotation, scale and per-sprite
timelines. The original windows show the words accumulating over the white
text cards. This is a separate service from the 1001 release at label 245.
The agreed R32 endpoint is the stable label-250 message on both histories.
The following presentation and apartment routes belong to the next goal.
