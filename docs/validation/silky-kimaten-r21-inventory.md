# Kimaten dynamic CG inventory

Windows installation, 2026-12-02. The inspection started from `kimaten-r20`
(`b10d26b2347155b979c1be29295797bec542504e`). Original game data and the
per-member offsets, hashes, call sites and frame traces are kept outside Git.

## Resource selection

The installed data archive contains 120 PSB files. The standing viewer uses 48.
The other 72 are PSB v4 models for 36 dynamic CG stems. All 72 have distinct
uncompressed SHA-256 digests. In the local patch executable, the graphics
library handler for group 48 dispatches at VA 0x49c500. Its load path goes
through 0x43b000 and 0x43bab0. At 0x43bb14 the loader reads the integer
`/E-mote/DATA` with default zero. Zero appends `.psb`, and a nonzero value
appends `_s.psb` to the supplied stem. The latter files therefore have an
original runtime selection path. The 261 static gallery AKBs use a separate
archive and playback path.

Tokenizing the 66 MES files and one library yields 915 group-48 call sites
across 15 modules. The counts below are static occurrences. Recollections and
story scripts can reference the same resource.

| Selector | Constant or argument-free sites | Symbolic argument sites |
| --- | ---: | ---: |
| 0, load | 118 across all 36 stems | 1 |
| 1, difference | 516 | 1 |
| 2 | 119 | 0 |
| 3 | 28 | 0 |
| 15, main | 131 | 1 |

For example, script-body PCs 0x22c85, 0x22ce1, 0x22d36 and 0x22d76 in
`01_02.MES` load one stem, then call 1, 15 and 2. The matching first
sequence in `KI_SCENE_01.MES` starts at PC 0x7235. The handler checks
`/Config/SceneSkip` before operating on the CG controller. Selectors 2 and 3
share a tail at 0x43b160, and selector 3 first passes its argument to
0x43b1e0. Their player-visible transition behavior still needs observation.

## Structural coverage

Run the `emote_inventory` example in `crysirror-puppet-eluna` with the local
PSB paths as arguments. It writes one JSON line per model. A nonzero status
indicates a parse, decode or sampled frame failure. The probe records metadata
even when frame publication fails after schema inspection.

| Measured item | Result |
| --- | --- |
| Timelines | 58 files with both main and sub, 14 with sub only |
| Texture sources | 179 DXT5 atlases and one A8 plane, across both suffixes |
| Main × difference combinations | 566 across 72 files |
| Frame conditions | Restore initial checkpoint, start main and indexed overlay, advance 0 and 17 ms, publish at 1280 × 720 |
| Observed frames | All 566 validate, all have visible geometry and masks. No missing texture, skipped feedback sprite or mixed mask chain was reported at the sampled instant. |
| Authored blend values, files containing each | 0 in 62, 19 in 58, 20 in 14, 274 in 20, 275 in 48, 277 in 58, 280 in 52, 284 in 64 |

Before A8 support, the same production decoder rejected the 1024 × 512,
524288-byte plane in `HG011700_1.PSB`. The synthetic decoder test checks all
channels including partial alpha, plus short and overlong input. The first
implementation used the D3D9 format's zero RGB defaults. Native draws 953
and 1021 instead read only the texture alpha and take RGB from the vertex.
The render-ready RGBA plane therefore supplies a unit RGB multiplier.
The on-disk resource is still one alpha byte per pixel. [Microsoft D3DFORMAT](https://learn.microsoft.com/en-us/windows/win32/direct3d9/d3dformat)

The inventory samples structure and frame publication. Visible playback in
the game, actual intermediate canvas values, and continuous differential
coverage across authored effects have separate acceptance criteria.
