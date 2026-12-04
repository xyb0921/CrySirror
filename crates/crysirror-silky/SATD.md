# Silky integration scope

## First investigation and café, 2026-12-03

The normal New Game route now reaches the first interactive investigation, the authored Move gate and the café in `01_02.MES`. [Investigation contracts](ROOM_MES.md) and the [desktop replay](../../docs/validation/silky-kimaten-r22-room-route.md) give the actual input, slot flags and comparison boundaries. Later chapters, notebook expansions and complete native save interchange remain open. The dated entries below describe their respective builds.

## SATD-silky-mes-boot

2026-11-30. `src/profile.rs` loads the verified Kimagure Temptation title checkpoint. `src/lib.rs` presents the first-visit menu through shared services. The preceding MES instructions do not run, so pre-title transitions and system flags from previous sessions are unavailable. Selections stop at the title boundary.

To close this record, trace the original execution from START through its library and MAIN, implement the observed native operations and waits, and replay both a fresh session and an existing native save through all admitted menu transitions. Record separately which script, audio, puppet and native-save behaviors have passed. Further story coverage should follow verified game-specific behavior.

### Opening checkpoint progress, 2026-11-30

New Game, Settings and Load now leave the title. The first four opening cards and the subsequent first 28 apartment messages are implemented in `src/story.rs`, `src/play.rs` and `src/ui.rs`. Save and Load use the reviewed apartment SaveData record in `src/slots.rs`. Native comparison covers the cursor, narration and named speaker. The pre-title program, general library dispatch, audio, exact opening transitions, other settings, complete native slot families and later story including the investigation still need implementation and independent validation. The current adapter stops before the next visual scene.

### First investigation checkpoint, 2026-11-30

The scoped reader now covers labels 0–141 in `01.MES`. `src/sound.rs` routes speech, effects and BGM through shared audio. `src/portrait.rs` maps the two observed E-mote views, indexed poses and voice curves to the shared puppet service. `src/slots.rs` supports later reading positions in a separate CrySirror checkpoint. The room-action menu reached after label 141 is the current waiting point. Next work starts with the native selection wait in label 144 and the room hotspot dispatch. Full native save interchange, exact effect and transition timing, general MES execution and progression inside the investigation remain open. See the [route evidence](../../docs/validation/silky-kimaten-investigation-2026-11-30.md).

### Waiting portraits and story toolbar, 2026-11-30

The portrait bridge now resolves a nested drawable's inherited stencil through its motion instance. Dynamic textured mesh geometry retains the authored icon pivot. The opening profile samples the pose and following idle track during message waits. Quick cursors and read markers are persisted under the session's save authority. History is scoped to the current playthrough. The investigation notebook and room interaction remain at the earlier boundary. [Replay and baseline comparison](../../docs/validation/silky-kimaten-portrait-toolbar-2026-11-30.md)

### System settings and portrait viewer, 2026-11-30

The title bonus page now enters the Anne Viewer through TITLE2.AREA. The native model and difference indices use the ordered timelineControl table. The settings adapter reads the shipped system and sound areas and persists settings outside game assets. Choice continuation and choice auto-save, E-mote CG playback, save initialization/deletion and returning to replay selection still require the corresponding native game workflows. The nested eye motion now supplies its parameterized clock to ordinary child layers. The same-action comparison confirms eyelid and sclera motion and shows a residual light band during closure. [Windows settings and viewer evidence](../../docs/validation/silky-kimaten-settings-viewer-2026-11-30.md) covers one viewer action and one saved opening scene. Other bonus modes, global native unlock import, complete transition timing and all costume/action combinations remain outside that evidence.

### Eye deformation and compositing, 2026-12-01

The portrait bridge now retains an enclosing mesh when an independent child mesh evaluation starts. The eye whites, irises, highlights and lids follow the same enclosing pose in the original mesh coordinate system. Darken compositing, stored-channel filtering and intermediate drawable withdrawal also apply during a blink. The blue checked costume, actions 001 and 002, and the corridor slot are covered by the [portrait comparison](../../docs/validation/silky-kimaten-eye-composite-2026-11-30.md). The other costume, expression and action combinations, the CG preview and the investigation remain outside this check.

### Standing portrait follow-up, 2026-12-01

The 48 standing models now exercise nested drawable domains, explicit instant-variable routing and ordered action changes on the SDK clock. The [standing portrait validation](../../docs/validation/silky-kimaten-portrait-parity-2026-12-01.md) separates the 8,640 model/action checks, native image comparisons and restored corridor behavior. The original and release player have independent blink clocks. Full per-frame equivalence across the Cartesian product of expressions, actions and viewer settings has not been measured. CG preview and investigation gameplay retain their separate scope.

### CG gallery, 2026-12-01

The desktop profile now reads the native CG groups, variant names, thumbnail sheets and scoped global progress for still-image browsing. [Gallery validation](../../docs/validation/silky-kimaten-cg-preview-2026-12-01.md) covers all three pages, the 261-variant traversal, partial progress and restart after gallery release. Scene replay, music playback from the extras menu, native global save export and the investigation controller remain open.

The multi-page difference sheet now draws its page fraction with the native atlas and offsets. All four pages of the longest group were sampled through the desktop gallery, including navigation back from the final image.

Keyboard input now follows grid focus in the overview and difference sheets. Full images can also be browsed in reverse across groups. The first two full images, both directions, pointer takeover and return from full view were checked against the native game or independent image decodes. Caption typography and the tint of the underlying caption in the footer remain visibly different; see the [gallery comparison](../../docs/validation/silky-kimaten-cg-preview-2026-12-01.md).

### Standing portrait fixed-clock comparison, 2026-12-01

Paired SDK and production captures now include hidden physics outputs and native
D3D9 vertices. Child mesh anchors, placement, pendulum bindings, pose publication
and short-loop fade timing were corrected in reusable code. The
[fixed-clock findings](../../docs/validation/silky-kimaten-portrait-parity-2026-12-01.md#fixed-clock-geometry-and-secondary-motion)
separate these checks from original Viewer sampling. Pre-update getters, random
blink timing, residual moving vertices and unmatched draw groups remain open.

The original eye draw samples continuous mask coverage. The shared Puppet
renderer now supports it, with an explicit profile for this adapter. The
fixed-head comparison isolates 120 native fractional edge pixels, and a separate
900-tick trace distinguishes the native blink curve from its random start times.
See the [mask and texture comparison](../../docs/validation/silky-kimaten-portrait-parity-2026-12-01.md#eye-mask-coverage-and-texture-sampling).
The sparse original Viewer motion samples still include unexplained differences,
in particular on action 164.

The [pendulum comparison](../../docs/validation/silky-kimaten-portrait-parity-2026-12-01.md#pendulum-and-spring-motion-on-the-fixed-clock)
isolated three shared runtime errors with paired native getter and geometry
captures. The five sampled hidden channels now match within 0.00063 on this
140-update action. Remaining fixed-clock image differences and original-window
phase identification keep standing portrait visual acceptance open.

The [still gallery caption comparison](../../docs/validation/silky-kimaten-cg-preview-2026-12-01.md#overview-caption-and-difference-sheet-composition)
now covers outlined selection text retained under the translucent footer.
The default font still has different glyph shapes from the original.

The [full-image comparison](../../docs/validation/silky-kimaten-cg-preview-2026-12-01.md#mouse-wheel-and-cropped-24-bit-images)
covers wheel traversal and 24-bit AKB canvas padding, including the exposed
title background in CG01.

The [pose publication and subtree comparison](../../docs/validation/silky-kimaten-portrait-parity-2026-12-01.md#sdk-publication-and-masked-children-of-nested-motion-hosts)
records the staged SDK writes and three restored masked drawables. The
first-driver-update mismatch and remaining geometry and pixel differences
still require original-runtime comparison.

The [CGMode focus comparison](../../docs/validation/silky-kimaten-cg-preview-2026-12-01.md#overview-focus-feedback)
covers original control captions, side-button art and clearing a locked
group's caption. The difference in caption typography remains visible.

The [fixed-clock SDK presentation](../../docs/validation/silky-kimaten-portrait-parity-2026-12-01.md#sdk-updates-and-the-displayed-pose)
now covers the first draw, explicit zero updates and restoring a waiting
portrait. The [bound action-164 capture](../../docs/validation/silky-kimaten-portrait-parity-2026-12-01.md#matching-the-native-draw-and-the-transparent-stencil-sources)
corrects the earlier action-index mismatch and identifies two transparent
contributors to the native stencil. Remaining work includes mesh subdivision,
rigid placement when parent shape inheritance is disabled, and same-clock
visual verification across the inventory.

The [R12 reference captures](../../docs/validation/silky-kimaten-portrait-parity-2026-12-01.md#r12-drawable-subdivisions-and-rigid-attachment-placement)
account for the blue outfit's rigid placement and all submitted vertex
positions on actions 008 and 164 at tick 30. The 48-rig capture still has
58 groups with different subdivision and one attachment with a reproducible
1.01214 px difference. Original-window playback and the remaining rigs
still require comparison before portrait acceptance.

The [R14 comparisons](../../docs/validation/silky-kimaten-portrait-parity-2026-12-01.md#r14-mesh-owners-and-one-shot-duration)
resolve early one-shot termination during expression changes and account for
45 more draw groups. Thirteen sampled groups still use different subdivisions.
At the measured ticks their positional effect is bounded below 0.00027 pixels.
Whole-game playback and fixed-clock driver comparisons remain separate parts
of standing portrait acceptance.

The ordered 180-action reference run identified a smaller vertical
physics difference before a front-hair bend threshold crossing on action
072. It later produces a repeatable 1.328 px displacement on action 164
even when automatic blink timing is controlled. See the
[ordered physics trace](../../docs/validation/silky-kimaten-portrait-parity-2026-12-01.md#isolating-the-blink-trigger-and-front-hair-motion).

[R15](../../docs/validation/silky-kimaten-portrait-parity-2026-12-01.md#r15-repeated-animation-targets-and-secondary-motion)
resolved the ordered front-hair displacement and the quiet-output boundary
in the shared codec. Remaining visual investigation moved to composition
of the portrait against the scene and phase-matched original-window captures.

[R16 through R18](../../docs/validation/silky-kimaten-portrait-parity-2026-12-01.md#r16-portrait-composition-against-the-scene)
corrected the outer stored-channel alpha blend, the modulate-2x vertex colour
and inherited deformation from a textured mesh owner. The last change removed
a reproducible intermediate-blink displacement with matching controller
values. Original-window sequence timings, the differing affine subdivisions
and the precision of the shared coverage target remain separately tracked.

### R19 baseline, 2026-12-01

Continuing story and Viewer portraits now consume the full elapsed host
interval after a long frame. The timer regression covers a 250 ms update,
restart and a backward clock. Original-window timing, remaining portrait
differences and the later MES controllers remain open. The
[R19 baseline record](../../docs/validation/silky-kimaten-r19-2026-12-01.md)
identifies the playable checkpoints and the scope of the repeated tests.

### R20 independent integration and standing portraits, 2026-12-02

The [integration regression](../../docs/validation/silky-kimaten-r20-a.md)
and [standing-portrait comparison](../../docs/validation/silky-kimaten-r20-b.md)
cover the installed Windows profile, original and integrated Viewer sequences,
story posture, active long frames, voice-driven mouth curves and both sides
of the mouse-release wait. Both differential probes can consume the same
measured schedule. Unmodified models retain independent random blink onsets.
The reports quantify the warm process-output phase relative to source-driven
visuals and the separate delay observed on first use of the audio device.

The general MES interpreter, later room interactions, animated CG, Scene,
Music and complete interchange of later original saves remain separate work.
