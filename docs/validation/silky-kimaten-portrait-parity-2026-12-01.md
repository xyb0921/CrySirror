# Kimagure Temptation standing portrait acceptance

Compare the installed `kimaten_patch.exe` with the release player in the Anne Viewer and in a private copy of the corridor story save. CG playback is a separate feature.

* The model inventory covers both views, twelve outfits and both expression banks (48 PSBs). Track the main timeline, expression, stance and blush difference tracks by their authored indices. Exercise each distinct facial rig, each selectable expression and the full set of action indices. Explicitly list which combinations have a native reference. Shared names alone do not establish equivalent geometry.
* Use the same outfit, pose, expression, blush and zoom. Capture the original client at the same logical canvas size. Keep both eyes, lids, brows, hairline, jaw and torso in their original canvas positions. Per-eye registration can diagnose local color errors but cannot establish alignment.
* Include action 001 and a turned head, open eyes, closure and reopening, both directions of a pose change, and return to an earlier action. Separate idle movement and phase uncertainty from repeatable draw or geometry errors. Include a second zoom to catch screen-space corrections.
* Check the same behavior after loading the corridor save and while the player waits for input. Fixes must apply to the underlying draw, deformation or timeline operation. Closing this work requires batch coverage, resolved visible failures, and native comparisons for the distinct behaviors counted as covered.

## Findings

* The face and the torso can both supply a parameter mesh to a smaller drawable in the same motion. For example the neck uses a 133 × 154 icon inside a 576 × 660 owner, and an iris occupies a 55 × 72 crop inside a 119 × 145 eye. Adding their normalized offsets together assigned pixels to the wrong domain. The drawable now evaluates its inner deformation and applies enclosing meshes in the coordinate system of each owner. A synthetic test composes 50- and 200-unit domains and checks the result in pixels.
* In the local 3.03 PSB, `metadata.instantVariableList` explicitly lists immediate controls. Horizontal gaze, head rotation and upper body rotation are ordinary difference tracks in a fading action. The graphics driver's timeline constructor looks up the separate instant-label set when constructing its variable record (`emotedriver.dll` image addresses `0x1000af06`, `0x1000d5aa`, `0x1001886e` and `0x10018efc`). The previous player treated all transition-control labels as immediate. After changing from action 002 to 008, the running timelines emptied but the three horizontal values remained 15, 20 and 15 respectively. Coming from 001 left their negatives. Both sequences now agree with starting 008 directly.
* The native viewer plays expression, stance and blush in parallel. It crossfades the main action over 24 SDK ticks and immediately stops the held actions identified by its selection table before switching. The two policies are independent. Zoom also moves the vertical pivot; the integer model scale alone does not determine its position.

## Release verification

The opt-in `all_standing_models_and_action_indices` test decoded 48 different local models and rendered 180 actions per model, rotating expressions, stance and blush. All 8,640 frames had valid geometry, visible parts and resolved textures. A separate ordered check on each model compared the settled head, gaze and body values for 008 started directly, after 001 and after 002. The structural sample covers every model/action pair; it does not compare every expression/action permutation against a native screenshot.

The original viewer and the release player were also run separately with the same controls. For the 14 longer recordings, the comparison kept the 1280 × 720 canvas fixed, chose the nearest animation phase over the whole head/upper body, then measured the absolute RGB channel difference in a fixed face region. No per-eye translation was applied. The native expression highlight was checked after costume and bank changes. The blue outfit results below compare the previous delivery with the current delivery against the same original frames. Values are medians over native frames, in 8-bit channel units.

| Recording | Previous | Current |
| --- | ---: | ---: |
| Action 001 | 8.72 | 6.15 |
| Action 002 | 10.07 | 5.84 |
| 002 to 008 | 28.61 | 8.15 |
| 008 with blush | 31.71 | 7.89 |
| 008 enlarged | 43.41 | 7.11 |

On the same fixed canvas, forward/backward-checked optical-flow features over both eye regions had median displacement of 0.47 px for 001 and 0.38 px for 002 against the original. The horizontal component was −0.42 px and −0.32 px respectively. Static control regions (the clothes rail, cabinet and costume thumbnails) also measured −0.32 to −0.33 px horizontally. The measurements include raster sampling as well as the independent animation clocks. Individual moving frames can differ more than the median.

The packaged Windows launcher reached the title using an isolated copy of the data directory. Both runs restored slot 001 to corridor message 82. Between frames 600 and 700, the portrait region had 107,662 changed pixels with standing animation enabled and zero with it disabled.

A second native viewer sweep sampled one expression/action pairing for each of the 48 costume/view/bank combinations, cycling through the 14 selectable expressions. It verified the yellow expression and action selection before sampling. The fixed-region comparison used 423 original frames and eight player samples per case; its median across cases was 6.91 channel levels. Rapid pose changes and blinking contribute to these independently sampled differences. Late frames from a previous attempt were excluded using the start of each final capture.

An ordered viewer run kept the blue checked costume and first expression selected and exercised every visible action from 001 through 180 in the original and packaged release. The native capture read the displayed row numbers after scrolling and checked the active yellow row. There were six native frames and seven player frames per action, for 1,080 and 1,260 frames respectively. The fixed-region median across actions was 14.24 levels. The largest case was 164 at 26.58. Review of the ten highest-difference pairs showed differing head and blink phases; the persistent doubled or displaced gaze from the reported action switches was not observed in those samples. This sweep checks behavior at sampled times, not synchronization of every animation frame.

To repeat the structural and ordered-gaze test with private copies of the model files, set `KIMATEN_PORTRAIT_MODELS` to their directory and run `cargo test --release -p crysirror-silky all_standing_models_and_action_indices -- --ignored`.

The release Puppet, Eluna bridge and Silky suites passed. Explicit codec library tests passed 106 of 108, including the new mesh-owner and instant-routing tests. The two failures are the same as the previously checked clean base (`timeline_hold_markers_do_not_pollute_authored_ranges` and `builds_single_cell_strip`). Regenerating the reflective API reference produced the existing fingerprint `9690ed4b60d1264c`. Proprietary PSBs, captures and saves were kept outside the repository.

## Fixed-clock geometry and secondary motion

The [paired probes](../../tools/emote-parity/README.md) used the same prepared
blue checked front-view PSB (SHA-256 `206309fd916004abbc45c7ffe6dcf61b2c3453466efc6514db837d9db65743af`),
1280 × 720 canvas and integer millisecond updates. D3D9 draw groups were matched
by atlas rectangle and shared vertex UV. Five ambiguous or unmatched groups in
the held-head capture are outside the geometry claim.

* A child with an omitted local coordinate still starts at the origin of its owner's mesh.
  Skipping mesh synchronization displaced both eyes vertically by 13.68 pixels
  relative to the native positions. With `head_UD=20`, all matched
  vertices are within 0.001 logical pixels. RGB mean absolute error in the fixed
  eye region (585,165)–(780,290) fell from 15.035 to 0.811 levels.
* Presentation on the rest bounding rectangle clipped moving geometry. The shared
  Puppet canvas transformation preserves off-rest geometry, UVs and masks together.
* The descendant mesh chain for shape markers omitted child-only combinator
  patches. Rigid facial motion could therefore leave a pendulum's anchor stationary.
  The chain now uses the same child patch as the descendant geometry, once per owner.
  At a held head change from 0 to 20 the native front hair reported −32.03726
  at the first updated frame. CS previously reported effectively zero.
* The physics solver uses model units. For the SDK default order, canvas
  translation enters the solver divided by presentation scale. The alternative
  translate-before-scale order keeps the translation in local units. A 20-unit
  vertical move at scale 0.51 gave −32.97079 for the native rear-hair variable
  with the default order and −27.08931 with the alternative order. Rescaling
  alone at zero translation produced no impulse. CS now reproduces both transform
  rules. Native `var_lr` is the pendulum tip and `var_lrm` the middle joint.
  A horizontal step that gave −10.61 and −23.55 previously returned these in reverse.
* The driver's drawn pose precedes the physics update that reads its anchors.
  Rebuilding and publishing geometry a second time in the same tick made the
  newest solver outputs visible one frame early. Both SDK and production Puppet
  paths now publish one pose. On two additional rigs whose physics getters
  already nearly agreed, publishing the first evaluated pose reduced the largest matched
  vertex error from 29.48 to 0.57 pixels and from 45.98 to 1.41 pixels.
  With default physics, the blue model's action 008 at frame 30 fell from
  8.72 to 0.006 pixels. Viewer action 164 (main index 166) measured 0.572 pixels.
* The 180-action sweep exposed a separate fade issue on the last two choices.
  When an authored difference timeline wraps, its transition consumes the remaining
  time after the seek. The native cursor rounds the proposed time before
  subtracting the loop end. On switching from 178 to 179, the native outgoing
  weight at frame 30 was 0.34659797. CS previously erased the track and now
  reports 0.34659761. A regression covers an exact boundary and thirty 60 Hz updates.

The controlled open, closed and reopened eye captures matched the native controller
outputs after the first update of each step. Fixed-region RGB errors were 0.74,
0.75 and 0.74 levels. Immediately after a setter and before an update, the native
getter retained the previous value while CS exposed the new value. Spontaneous
blink timing also differs across hosts. In the reference driver the first two blinks
began on frames 47 and 108 in repeated runs. Equality of the public clock alone
does not synchronize its random interval generator. Results with differing blink
values remain separate from held-pose and vertex validation.

## Eye-mask coverage and texture sampling

In the fixed-head reference, D3D9 draw 1419 sampled the eye atlas on sampler 0
and a canvas-sized RGB565 mask on sampler 1. The pixel shader multiplied the
fragment alpha by the mask's green channel. Within the fixed eye region the
mask contained 120 partially covered pixels at 51 distinct intermediate levels.
The existing Puppet stencil admitted source alpha at or above 0.5.

The shared renderer now accepts an explicit continuous-coverage mask profile.
It renders the declared source meshes to a cleared, reusable single-channel target
and applies the result to each covered fragment before blending. A part that reads
its destination retains a separate colour snapshot. The Silky standing player and
the fixed-clock probe select the measured profile. Existing Puppet data keeps
threshold stencil clipping by default. The coverage buffer uses eight bits;
it does not reproduce the reference GPU's six-bit green quantization exactly.

With the same PSB, placement and update sequence, RGB MAE on those 120 pixels
fell from 1.944 to 0.675 levels. Across the complete fixed eye window it fell from
0.811 to 0.796. The native driver's 2048 × 2048 BC3 atlas and the CS-decoded atlas
differed by at most one byte level per RGBA channel, including the sampled eye's
55 × 73 UV bounds. These comparisons used the original canvas and texel coordinates.
The explicit Vulkan regression exercises 25% coverage, inversion, two overlapping
sources, a fresh mask set and the legacy threshold path. A second test exercises
destination reads under both clipping profiles.

In a 900-tick neutral run the native driver initiated eight blinks and CS initiated
six. Among the complete cycles, eighteen pairs had exactly the same sequence of
millisecond updates from the start of closing through reopening. Their maximum
eye-controller difference was below 0.000001. This isolates the blink curve from
the timing of its random trigger. The ordered 180-action sweep agreed on all
sampled timeline weights. On 51 sampled frames the only exposed variable difference
was `face_eye_open`. The separate rig sweep rendered 48 models, exercised all
14 selectable face indices and agreed on all sampled public variables and weights.
Each rig was sampled with one action in this last comparison.

On starting Viewer action 164 directly, the native blend getter returned 1
before its first update, where CS returned 0. It agreed after the first update.
At frame 30 the public action and face variables agreed, while the hidden
horizontal hair variables still differed. The 0.572-pixel residual above and
the original Viewer comparisons therefore remain open.

The Windows release was started with the installed patch executable and a copy
of slot 001. It restored story message 82. Of the sampled corridor-region pixels
95,096 changed over 100 idle frames with standing animation enabled and zero
changed with it disabled. The static gallery also repeated its twelve release
replays, including the final image of the 261-variant traversal.

A closer original-Viewer comparison on actions 154–165 sampled CS every two
host frames, with 60 candidates per action and six original window samples.
It used the same 1280 × 720 logical coordinates. Action 164's median facial RGB
error in this run was 6.11 levels and its closest sample was 3.62. Action 161
measured 12.08 and 4.25 respectively. The original captures have no timestamp
inside the native E-mote timeline. The six samples per action establish input
and appearance coverage; they cannot identify every difference as animation
phase or establish frame-for-frame visual parity.

The final coverage CSV joins all 8,640 passing structural rows with the
two fixed-clock sweeps and two original-Viewer sweeps. Each reference method
covers 227 distinct model/action pairs: all 180 actions on the blue model plus
one case for each of the other 47 models. The two methods sampled different
action/face selections on some rigs. Empty visual columns are intentional.
The comparison tool retains the measured values instead of labelling every
rendered frame visually equal.

The Windows player used for these checks has SHA-256
`5cb4b102a99c1208bc5dc6d059ccc78dcda9ba7fe2653e5e104af09dc87195cc`.
The release libraries passed 12 Puppet, 15 Eluna, 18 Silky and 33 wgpu tests.
The opt-in three-test model suite passed separately, as did seven Puppet
snapshot/frame integration cases, thirteen filtered Siglus E-mote tests, eight
API documentation tests, and the three explicitly run Vulkan coverage, Darken
and legacy stencil cases. Unexecuted ignored tests are outside these counts.
The codec suite had 111 passes and the two previously recorded baseline failures.
The public API fingerprint with the optional coverage field is `e7752af42e5787e2`.

## Pendulum and spring motion on the fixed clock

The blue checked front-view model maps Viewer action 164 to main timeline
index 166. Run the paired capture with `tools/emote-parity/blue-action-164.json`
and region `585 165 780 290`. It records five hidden outputs on all 141 ticks
and the original-canvas eye region on ticks 30 and 90.

1. A FreeMote serialization round trip preserved all five output curves in each
   runtime. Setting only the front pendulum's bend volume to zero on a private
   copy isolated two equal and opposite contributions to the horizontal joints.
   A second copy advanced only the starting oscillator phase by a quarter turn.
   The resulting sine and cosine traces independently exposed the amplitude.
   The driver started increasing it on tick 20 when the magnitude of the shaped
   vertical output exceeded 28. CS used the middle joint's horizontal output
   and started on tick 92. The runtime now uses the vertical output, including
   when the model does not export that output under a variable name.
2. Controlled host updates from 8 to 167 ms isolated the native 1.1-tick
   substep limit for the bend oscillator. A 20-pixel horizontal coordinate
   change tested the independent spring controller at 16, 17, 24, 33, 50 and
   75 ms. The 1.1-tick integration reproduced the reference spring outputs
   within 0.000004 over three moving frames at each interval.
   `tools/emote-parity/pendulum-step.json` repeats the 24 ms case on the
   untouched prepared blue model.
3. The pendulum projected a 48.0078125-unit segment back to its authored length
   of 48 on the first native update. It preserved a 0.002-unit direction on a
   segment with length 0.001 and projected a 0.02-unit direction on that same
   segment. The old CS guard compared the excess; it now tests the length of
   the direction before normalization. The small excess changed the moving tip
   later in the action even with the other physics outputs aligned.

| Native getter, maximum absolute error across 141 samples | Prior | Corrected |
| --- | ---: | ---: |
| Front hair horizontal, tip | 5.402595 | 0.000137 |
| Front hair horizontal, middle | 5.304953 | 0.000304 |
| Front hair vertical | 0.166518 | 0.000289 |
| Bust vertical | 0.088937 | 0.000625 |
| Parts vertical | 0.101187 | 0.000368 |

The tick-30 D3D9 capture matched 59 drawable groups at shared authored UVs.
Their largest vertex distance fell from 0.571562 to 0.000449 logical pixels.
In the fixed eye region, mean absolute RGB error fell from 1.9390 to 1.1151
at tick 30 and from 2.9685 to 0.9532 at tick 90. The region still has pixel
differences. The geometry measurement covers uniquely identified matched
draws. It cannot establish equivalence for other draws or intervening pixels.
Three synthetic Rust regressions exercise independent axis triggering, native
update subdivision and small-stretch projection. The codec release suite
reported 114 passes and the same two baseline failures listed above.

The production desktop player restored slot 001 on message 82 and waited for
input. Between headless frames 600 and 700, 96,487 pixels in the portrait region
changed with standing animation enabled, and zero changed with it disabled.
In the original-window comparison for action 164, six native samples were
compared to 60 player frames on the same logical canvas. Median facial RGB
error was 6.48, with a closest sample at 3.62. Action 161 measured 12.16 and
4.08. Fixing the native-clock solver therefore explains the measured moving
vertices; the independently timed window comparison still has residual error.
In a fresh direct action 008 run, tick 60 had `face_eye_open` 2.125 in the
reference and 9.375 in CS. This sampled a different blink phase. The pending
limits also include visible color differences on opaque pixels away from the
eyes, and draws without an unambiguous correspondence.

A private probe with a 0.001-unit link and starting separation 0.015626 made
opposite branch choices near the native normalization boundary. At exactly
0.015625 both retained the direction. This is a synthetic edge case; the
real-model measurements above use untouched source data.

Changing the synthetic player's X coordinate to −64 restored agreement at
0.015626. The native result was stable across the six tested placements.

The R5 Windows executable had SHA-256
`16EF6E4E21168D21F29D224A3C9E2A1BD9A98FA3BF296D7B16564EA4A11839D1`.
The 19 default Silky tests, three opt-in portrait tests, 15 Eluna tests and
13 filtered Siglus E-mote tests passed in release mode. The joined matrix
contains 8,640 structural cases across 48 models, 180 actions and 14
rotating expression values. The native driver and original Anne Viewer
each supplied visual measurements for 227 distinct model/action pairs.
Each method sampled all 180 actions on the blue model and at least one
selection on every model.

## SDK publication and masked children of nested-motion hosts

On the fixed-clock blue model the native driver retained its published pose
between a variable write and the next update. A controlled eye or head getter
also retained its last evaluated value. An ordinary cheek variable was
immediately readable while the image still showed the previous frame. The
Silky bridge now submits SDK writes through the player controller, including
voice input before advancing. The editor's eager parameter API is separate.
The `variable-publication.json` plan captures the last presented image and the
first updated image on the same 1280 × 720 canvas. Immediately after requesting
closure, mean RGB error in (585,165)–(780,290) fell from 14.45 to 0.72. After
requesting reopening it fell from 14.53 to 0.75. Before the *first ever*
update the native driver returned a blank surface and CS already had a pose.

The native Difference controller also retained its published weight after
an immediate blend write until a positive update. An update of zero did not
publish it. Consecutive commands used the last requested weight to start a
new transition. Setting a weight on a simple parallel track left its
reported weight at one. A codec regression covers these sequences separately.

Action 164 revealed a second defect on opaque pixels below the face. A type-3
host scheduled an external motion and exited dynamic traversal before visiting
its own authored children. The native draw trace and the PSB atlas identified
three clipped draws from those children. The production evaluator now visits
both. In the same 16 × 32 neck region at (624,304), mean RGB error fell from
18.59 to 3.57 at update 30 and from 16.75 to 1.34 at update 90. Across the
jointly opaque image, the number of pixels whose worst channel differed by
more than 30 fell from 698 to 313 and from 835 to 421. The native captures
were identical between those paired runs. Eye-region error at both ticks
was unchanged by the subtree correction.

Five opt-in Silky tests passed, including all 48 models × 180 action indices,
SDK publication and the three masked drawables. The two prior codec failures
in `timeline_hold_markers_do_not_pollute_authored_ranges` and
`builds_single_cell_strip` still failed with their original assertions.
Three of 64 draw groups had no atlas/geometry match in the latest action-164
comparison. Matching atlas bounds alone does not establish matching vertex
positions. Startup presentation and the remaining visual differences keep
portrait acceptance open.

## SDK updates and the displayed pose

The native driver presented a transparent canvas until its first update.
Moving the player, changing its scale and replacing a facial timeline all
left the last image available for drawing. An explicit zero-duration update
published the newly evaluated controls and placement on the same clock. It did
not advance the Difference blend transition. A zero following a positive
step could publish secondary motion computed by that step. Repeating the
zero after it settled produced identical RGBA pixels.

The SDK canvas now retains the scene and transform published by the last
update. The working controller can accept commands between draws. Silky
issues a zero update when loading a static portrait or applying controls
while animation is disabled. Editor clients can still request their working
geometry directly. The trace plan is `tools/emote-parity/sdk-presentation.json`.

On the fixed 1280 × 720 canvas, the old player rendered 228,119 surplus
silhouette pixels before its first update. Both sides now have zero. For the
unpublished scale/position change, mean absolute RGB error in the fixed
(585,165)–(780,290) region fell from 61.41 to 0.72. For publishing the
eye-close command with zero elapsed time it fell from 20.20 to 1.64.
The enumerated public variables and active weights matched at all 26
samples. Hidden physics outputs and fixed-clock pixel residuals are separate
measurements.

The 48-model, 8,640-pair structural test now samples the published SDK canvas
and checks four settled action histories per model, including 008→002→008.
The release desktop restored slot 001 to message 82 in two isolated runs.
Frames 600 and 700 had zero changed portrait pixels with idle playback off
and 91,863 with it on. The inactive restored face also matched the preceding
verified restore pixel for pixel.

## Matching the native draw and the transparent stencil sources

The earlier three-unmatched-draw result for Viewer action 164 compared
different actions. The older native trace used table index 163. Viewer
action 164 selects index 166 (`g3_028`). The new
`tools/emote-parity/capture_geometry.py` runs both players on the same
model and sample plan, checks the action and active track set, and records
the plan, model, binaries, capture and image hashes. At tick 30 on the
blue outfit with the first expression, 62 of 64 native draw groups matched
a single CS atlas rectangle before the correction.

The remaining two native draws were textured right-arm parts in the
intermediate stencil. A controlled PSB copy with half opacity submitted
the same geometry twice, with diffuse `0x80808080` on the colour pass and
`0xffffffff` on the mask pass. The zero-opacity colour frame still
contributed to the original stencil. The nested type-3 mask resolver now
retains these active frames by structural ID. The shared E-mote puppet
adapter supplies independent full-opacity mask geometry when the colour
draw has a different opacity. This also handles two descendants with the
same display label. The real-model regression checks both source UVs,
colour visibility, mask vertex opacity and references from visible parts.

All 64 groups now match by UV. Flipping only parent shape inheritance
(bit 25) on a private copy also isolated a geometry discrepancy in one
attachment. With the authored flag cleared, per-vertex parent deformation
must stop, including deformation from an enclosing motion. Applying that
change reduced maximum distance at shared UVs on this part from 11.852 to
2.261 logical pixels. Its 30 common vertices still have the same
translation discrepancy. The other 63 draw groups are within 0.00045
pixels at the common UVs in this sample. Different tessellations can have
matching corner positions and different rendered interiors. Vertex counts,
triangles between common UVs and the remaining translation need separate
comparison. The model, its original resources and normal save were not
modified for the controlled comparison.

## R12 drawable subdivisions and rigid attachment placement

Native captures with only the scalar `meshDivision` changed to 1, 2, 4,
10 and 20 show that the drawable shares a subdivision budget between its
axes. When the icon samples part of a mesh domain, the driver scales the
budget by the ratio of the icon's width plus height to the domain's width
plus height, truncates it, then divides it between axes according to the
icon's aspect ratio. An undeformed quad can become a subdivided mesh on
the next published update. In separate native captures, changing the
dimensions of a single crop reproduced this rule below and above the
owner's extent. Moving just the icon origin retained the subdivision.

At the parent-shape boundary the outer meshes still move the entire
attachment. The reference point for that displacement is the layer origin
*after* the local mesh and inner parents deform it. Moving the child or
its helper 40 units produced the same native change. Moving the atlas
origin instead did not produce that change. The runtime evaluates the
outer deformation at that point once and preserves the inner vertex shape.
The previously unexplained 2.261-pixel offset on action 164 fell to less
than 0.00013 pixels on the measured attachment.

| Blue outfit, first expression, update 30 at 500 ms | Native groups with every vertex matched | Vertex comparisons including repeated passes | Maximum distance on the 1280 × 720 canvas | Mean absolute eye-region RGB difference (0–255) |
| --- | ---: | ---: | ---: | ---: |
| Action 008 | 64/64 | 6,719 | 0.00030 px | 0.732 |
| Action 164 | 64/64 | 7,578 | 0.00056 px | 0.746 |

The eye region stays at (585,165)–(780,290) for both drivers. Each iris
now has 140 vertices on a 9 × 13-cell grid, where the previous 20 × 20-cell
grid had only four matching vertices. The rear-hair publication test now
checks the native vertex counts (4, 4, 110) before placement, on the
first update and on the second. It checks every vertex against the resting
quad at its own UV and the measured maximum displacement of 21.80008 px.
The former assumption of a constant vertex count did not hold in the
native trace. Placement still leaves the published pose untouched until an update.

The release Silky suite passed 28 tests including all 8,640 structural
combinations. The Puppet and Eluna suites passed 27 tests with one ignored.
The Siglus E-mote filter passed 13 with four ignored. The codec passed 118
with the two previously recorded failures still present. In the release
desktop, slot 001 restored to corridor message 82. Between frames 600 and
700 the inactive portrait had zero changed pixels and the animated one
had 94,105.

The 180-action fixed-clock sweep on one model and the 48-model sweep on
representative actions were repeated on this build. A separate D3D9
geometry capture for each of the 48 models matched 2,227/2,227 groups to
a unique CS atlas rectangle. Of those groups, 2,169 matched at every
vertex. The largest measured vertex discrepancy was 1.01214 px on an
attachment in `TA01_H0813`, even though all 42 vertices of that part
participated. The other 58 groups' differing subdivisions also remain open.
The original game window and the desktop Viewer were compared separately
on actions 008 and 164. Those independent playback clocks still give
different face images. Neither those samples nor the two fixed-clock frames
establish visual parity across the inventory.

## R14 mesh owners and one-shot duration

A cropped skirt on `TA01_H0813` was receiving the scalar subdivision budget
of a later, flat layer. In a private copy, changing the outer deformer from
16 to 8 changed the native strip grid from 9 × 6 to 4 × 4. Changing each
of the three later layers had no effect. On a two-deformer arm, changing the
inner owner from 8 to 50 changed the native grid from 2 × 3 to 12 × 14.
The codec keeps the scalar budget with the active deformation's domain.

Two displaced patches with the same domain also need their respective
composition rules. The arm required successive deformations in owner space.
Adding the displacements there gave a maximum error of 1.01214 pixels.
Applying both in sequence reduced it to 0.00014 pixels. Rear hair on the
same inventory exercised the additive combine flag. Changing only that
flag in the reference model changed the composition. A noncombining
intermediate layer stops the mesh-combine search even when the layer has no
displacement of its own. Synthetic tests exercise both sides of that boundary.

In the 48-rig draw capture, 2,214 of 2,227 native groups now matched every
submitted vertex at the same UV, up from 2,169. Every previously complete
group retained its match. The largest distance at a shared UV was 0.05486 pixels.
At 500 ms the blue outfit's actions 008 and 164 each matched all 64 groups.
Their maximum vertex distances were 0.00030 and 0.00056 pixels, respectively.
The other 13 groups have different topology: the reference subdivides
12 brows where CS draws a quad, and CS subdivides one chest where the
reference draws a quad. Their interiors were also checked against an affine
map derived from three actual UV corners. Summing the maximum residuals
of the two meshes bounds the positional discrepancy anywhere both triangle
sets cover the same UV. The bound was under 0.00014 pixels on the brows
and 0.00027 pixels on the chest in these frames. The bound excludes
fragment colour, masks and samples outside the common coverage. These
draws remain recorded as different topology.

Switching expressions while holding one main action exposed a separate
timing error. On `TA01_H0007`, Viewer action 053 (`g1_007`) has no explicit
end time. Body and gaze keys extend to tick 80 while a later track ends
at tick 55. CS used the end of the last nonempty track. The reference
driver still reports weight 1 at 1,333 ms and releases the action at
1,350 ms. The runtime now takes the latest end among the tracks when
there is no explicit timeline end. A regression covers reversed track
order, an empty final track and an explicit end.

At 1,000 ms, the previous CS frame had 11,240 missing and 16,190 extra
silhouette pixels relative to the driver. R14 had 14 missing and two
extra. Mean absolute RGB difference over the fixed rectangle
(450,40)–(820,440) fell from 26.65 to 1.31 on the 0–255 scale.
Use `tools/emote-parity/unequal-track-end.json` to reproduce the original
release boundary and the intermediate pose.

The new expression sweep switched through each model's own face bank
without restarting its main action. All 336 samples across the 48 models
agreed on enumerated variables and active timeline weights at the probes'
tolerance of 0.00001. Fixed-region RGB difference ranged from 0.47 to
1.50, with a median of 0.72. In the blue 180-action sweep, all sampled
weights agreed. Four Action 008 histories were also replayed. At the final
sample their weights agreed. Direct 008 and 008 → 002 → 008 had differing
blink values. The latter pair of endpoint colour comparisons must therefore
be interpreted with their recorded eyelid state.

The release Silky suite passed all 28 tests, including 8,640 model/action
combinations using the private standing models. Puppet and Eluna passed
34 tests with one ignored. The Siglus E-mote filter passed 13 with four
ignored. The codec passed 121 with the two baseline failures listed above.
The release desktop restored a copy of slot 001 to message 82 and stayed
there. Across frames 600–700 the portrait region changed at 99,158 pixels
with standing animation on and zero with it off.

The ordered desktop action replay compared 1,260 fresh player captures to
1,080 archived original-window frames across 180 actions. The median of the
individual action medians was 9.05 RGB levels. The corresponding 48-model
replay compared 384 player captures to 423 original frames, with a median
of 5.30. The 8,640-row coverage matrix records the structural, fixed-clock
driver and original-window results in separate columns.

Sparse comparison of a direct replay for actions 008 and 164 gave face
medians of 13.10 and 30.34. A second replay selected 006 → 007 → 008 and
162 → 163 → 164 to reproduce the immediately preceding actions, and
captured every two desktop updates. The reference files were the same six
original frames per action. Matching their chronological order on the fixed
head/upper-body crop yielded face medians of 5.05 and 5.33. On action 164,
the matched CS samples were 128, 352, 640, 896, 1184 and 1536 ms after the
click. On the fourth original frame the eyelids were closed while the
matched CS frame had open eyes. Within a fixed eye rectangle, from
(146,202) to (291,260) in the original client crop, the mean RGB difference
was 34.45. The remainder of the measured face averaged 6.97. A stationary
wall patch averaged 0.87 on all six samples. The complete fourth-frame
face difference was 13.05. History and sample density both changed in
this replay. The original window did not expose an identical animation
tick, so the residual on matching eyelid states still needs investigation.

### Isolating the blink trigger and front-hair motion

In the ordinary 90-second action sweep, 44 of the 180 snapshots differed
on one public variable, `face_eye_open`. The development probe's
`--fixed-blink` experiment copied the prepared PSB and set each eye's
maximum random interval to its minimum. Both drivers received those same
fixture bytes and the original 180-action plan. All 180 samples then agreed
on the enumerated variables and weights. The largest upper-body region
difference fell from 3.26 to 1.66 RGB levels. Ordinary and experimental
results are kept separate in the reports.

Vertex capture uncovered a residual independent of blinking. Starting
action 164 directly matched the reference vertices within 0.00056 pixels
at 500 ms. Entering it after the preceding 163 actions gave a front-hair
displacement of 1.328 pixels. Both the native and CS images in this
single-draw capture exactly reproduced their respective images from the
full ordered sweep. At action 142 the displacement reached 1.485 pixels.

Five hidden physics outputs were sampled during the ordered replay.
Isolating the bend contribution with a second copy with zero bend volume
and a third with a quarter-cycle shift revealed the first different power
decision on update 2,158 (action 072, update 28). Front-hair vertical
output measured 27.992832 on the reference and 28.003662 on CS. Across
this update the reference reduced bend power from 0.15375 to 0.12375,
while CS increased it to 0.18375. The same threshold of 28 therefore
sends the bend oscillator down opposite paths. This explains the later
front-hair phase difference. The cause of the smaller upstream vertical
output error remains open. Starting the ordered replay at action 042
still reproduced the crossing in 072. Starting at 055 or 060 placed both
drivers on the same side of the threshold. This build retains the measured
native threshold.

On the release GPU, all 19 canvas snapshot tests and the frame-history
test passed with ignored cases explicitly enabled. The packaged Windows
command also reached the title using an isolated copy of its data directory.

## R15 repeated animation targets and secondary motion

During a 960-update sweep beginning at action 042, the first different
bend decision occurred on action 072, update 28. Holding the attachment
fixed removed the input that triggered it. Removing the front hair's spring,
gravity, initial velocity and bend on a separate reference fixture retained
the attachment discrepancy. This localized the first error upstream of the
spring. The shared E-mote player restarted a head transition when a second
difference key requested the same target with a later arrival. The native
driver reached the target at the earlier deadline. A unit test also checks
that a request to reach the same value *earlier* does replace the transition.

The front-hair vertical value at the crossing was 27.99290 on the reference
and 27.99295 after the change. Both selected the same branch at 28. Across
720 samples in the 180-action sweep, the largest tip and middle horizontal
differences fell from 1.912 to 0.000194 and 0.000555 respectively. At the
end of the ordered histories for actions 142 and 164, all vertices of all
58 submitted groups matched by UV. Maximum displacement fell from 1.485
to 0.000324 and from 1.328 to 0.000488 logical pixels respectively.

A separate native experiment isolated small pendulum outputs. The driver
suppresses all three final outputs together while each magnitude is at most
0.01. A value of 0.010001 retained the smaller siblings. Bend and gain
participated before the decision, including components without a variable
binding. The shared physics step now makes that decision after evaluating
the three components. A synthetic boundary test and the private two-driver
`pendulum-quiet.json` replay cover this case.

The packaged release restored slot 001 to corridor message 82. Frames 600
and 700 had zero changed portrait-region pixels with the animation disabled
and 99,158 with it enabled. The 8,640 structural combinations passed.
The codec library had 123 passes and the same two previously recorded
baseline failures. These timing fixes did not settle image compositing:
the matched action-164 geometry still had a large channel difference on
partially covered hair pixels.

## R16 portrait composition against the scene

On the ordered action-164 frame, both renderers produced alpha 94 at
client pixel (593,178). The native transparent render target contained
RGBA (42,11,20,94). CS contained (70,15,31,94). Changing only the
reference target's clear colour separated the inner puppet draw from
the scene composite. The native pixel was (42,11,20,255) over black,
(203,172,181,255) over white, (72,72,121,255) over blue and
(98,43,30,175) over a partial-alpha destination. These observations
require source-over RGB in stored channel space and accumulated destination
alpha. The desktop scene compositor had been interpolating linear-light RGB.

The shared CPU and GPU compositors now accept an explicit stored-byte
source-over operation. The Silky story and Anne Viewer select it for
the rendered E-mote layer. A five-background GPU regression exercises
the public scene operation. A CPU regression covers opacity and destination
alpha. Both use synthetic inputs. On action 164, all five sampled output
pixels matched the driver exactly. Over the 10,505 partial-coverage
pixels where the two earlier alpha values were within one level, the
observed transparent-target RGB MAE fell from 32.07 to 0.50 on the
0–255 scale. Across the other four targets it measured 0.42–0.50.
These figures are for the R16 composition change in isolation.

The comparison tool also reports the error on the native partial-alpha
pixels of each fixed rectangle, including pixels where CS lost coverage.
See [the driver comparison procedure](../../tools/emote-parity/README.md)
for the optional reference-canvas clear and the provenance of the
unmodified game input.

## R17 texture colour modulation

An opaque facial pixel isolated a further discrepancy before the outer
composite. On the captured draw the bound colour texel was
(255,251,239) on both sides. The submitted native diffuse colour was
`0xff808080`, including unit alpha. The D3D9 shader multiplies texture
and normalized vertex colour and then applies its constant (2,2,2,1).
The bridge's previous RGB gain, 255/128, rounded the common 128 vertex
byte to an exact multiplier of one. The shader gives 256/255. The shared
Eluna bridge now applies the measured gain to the modulate-2x variant.
A synthetic colour test covers the 128 vertex byte, a saturated byte,
a darker byte and independent opacity.

The opaque facial pixel now reads (255,252,240) in both render targets.
At the end of ordered action 164 the fixed eye-region MAE fell from 0.730
to 0.183; the maximum per-channel error was 4 levels on both transparent
and blue backgrounds. With the same geometry, the outer hair-edge error
across five backgrounds measured 0.31–0.41 levels. These are fixed-clock
driver measurements. The normal game window has an independent blink clock.

## R18 inherited deformation from textured mesh owners

Starting the blue outfit on Viewer action 001, waiting 90 updates and
switching to 008 reproduced an eye defect independently of the native
and CS random seeds. On update 30 after the switch, both public eye
getters returned 4.6875. The whites and shadows of the eyes differed
by up to 4.54 logical pixels at the same UVs. The open and fully closed
images did not exhibit this error.

Two private model controls isolated the owner. Flattening only the right
eyelid mesh displaced the original driver's right-eye vertices by up to
8.93 pixels. Replacing the textured owner with a blank mesh specifying
exactly the same size and pivot left its children's native vertices
identical. CS tracked the blank owner correctly. Its textured counterpart
had been propagating a domainless patch, so a descendant evaluated it
in a cropped child rectangle. The codec now resolves a deformed textured
owner's rectangle from its current atlas icon, layer offsets, pivot and
resolved dimensions before passing the mesh down the hierarchy.

A synthetic regression with differing cropped sizes, an off-centre pivot
and a non-unit resolution failed at (-12,-8.4) and now maps the child's
top-left vertex to (-19,2). On the actual action transition, all 64 native
draw groups matched by UV. The largest vertex discrepancy was 0.000353
logical pixels. The 23 matched images include closing, closed and reopening
as well as a settled frame. The fixed eye rectangle had 412 pixels with
an absolute channel error above 16 on update 30 and 566 on update 33.
The new captures had zero such pixels on all 23 updates. The largest
remaining channel error in this sample was 6 on the 0–255 scale.
The [replay procedure](../../tools/emote-parity/README.md) uses the same
model and reference recording for both generations and does no spatial
image registration.

### R18 verification in the renderer and the game

| Comparison | Coverage | Result |
| --- | --- | --- |
| Structural model/action regression | 48 PSBs × 180 actions | All 8,640 rows passed |
| Fixed-clock driver at update 30 | 180 ordered blue-outfit actions, 48 rig samples, 336 expression samples | All reported controller values and timeline weights agreed. Maximum head-region RGB MAE per sweep was 0.125, 0.173 and 0.177 on the byte scale |
| Fixed-clock driver during action changes | 180 additional eye images at independently selected updates, including 171 fractional eyelid positions | Across the fixed eye rectangle, no pixel exceeded 6 levels in any RGB channel. Maximum eye-region MAE was 0.206 |
| Original game and CS on the same logical canvas | 1,080 original action frames and 423 rig frames, compared with 1,260 and 384 CS frames | Median of the per-case face errors was 8.78 for actions and 4.885 for rigs |
| Original Viewer control changes | 698 original and 588 CS frames in 14 sequences, including blush, zoom, bank and view changes | Per-case median face errors ranged from 2.74 to 5.30 |
| Story while waiting for input | Packaged launcher, isolated slot 001, corridor message 82 | Frames 600 and 700 differed at 100,178 portrait pixels with animation enabled and zero with it disabled |

The native driver controls use the same privately prepared model on both sides.
For the intermediate-eye sweep, a native-only recording supplied 5,400 eyelid
values before the CS images were examined. Both engines then replayed all
180 actions in order. The 48-rig geometry capture had 2,214 complete draw-group
matches out of 2,227. Across common UV vertices the largest displacement was
0.00324 logical pixels. The remaining thirteen groups use the affine subdivisions
described in R14.

In the original Anne Viewer, action 161 had the largest error in the sparse
seven-frame CS replay. Its median face-channel error was 26.98. Replaying the
preceding actions with the recorded wall-time intervals and sampling at 32 ms
reduced it to 10.61. Sampling the same CS sequence at 16 ms reduced it to 7.91,
with individual samples between 3.30 and 13.08. Dense captures of actions
008 and 164 measured 4.78 and 5.07 respectively. Frame selection used the
whole head/upper-body crop in chronological order. These recordings establish
a measurable sampling effect. They do not expose the original game's exact
animation update or prove the origin of all remaining differences.

As a diagnostic, forward/backward-checked feature tracks in the fixed face
rectangle measured median displacements of 0.27–1.41 logical pixels for the
six action 161 samples. Projecting those vectors onto the local CS motion
between the adjacent captured frames gave timing offsets between −7.42 and
+4.60 ms. The residual median vector lengths ranged from 0.18 to 0.62 px.
No images were registered, displaced or warped for the comparison. The timing
estimate is inferred from movement. A noninteractive private desktop did not
keep the original game running past initialization, and its hidden-window
capture on the ordinary desktop returned black. Neither test supplied an
independent reference frame. Exact original-window timing remains open.

The release Silky suite passed all 28 tests with local fixtures enabled.
The codec library passed 124 tests and retained the two documented baseline
failures. The unaffected image integration test also remains blocked at
compilation by two initializers missing `ImageTransition.rule_table`.
The release Puppet suite passed 35 tests, with one ignored. The Siglus
E-mote selection passed 13, with four ignored. The earlier shared GPU
validation for the same compositing change passed 21 tests. The four Python
comparison tests passed. Ignored tests are excluded from these pass counts.
The tested R18 Windows player SHA-256 is
`9DDA3AA65A9E374A4127A806C272E35516A915640488EAB0CA88D6F3308E5801`.
