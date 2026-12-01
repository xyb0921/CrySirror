# Kimagure Temptation R19 development baseline

The owner accepted R19 on Windows on 2026-12-01 as the starting point for further standing-portrait work. The baseline is based on `83ddbe5a3b95a264b80770dd12ae9fc4a2cb7ee1`. Its installed-game profile reads the reviewed Japanese patch executable, `kimaten_patch.exe`, and the original ARC archives from the user's installation. The private acceptance player has SHA-256 `5404a4b6130014b42bf7a60762d51b52e5f977c52b2461ba37737cc119ef67ed`.

## Supported path

| Entry | Verified extent |
| --- | --- |
| Title and opening | New Game, opening cards, dialogue 0–141, backgrounds, standing portraits, BGM, voice and effects up to the first room-action menu. |
| Story controls | System and Sound settings, text advance, held skip, auto, message history, manual and quick save/load. Early apartment records and later CrySirror reading cursors have different restore contracts. |
| Anne Viewer | Costume, model view, stance, expression, blush, zoom and action changes. The restored corridor scene and Viewer use the same portrait service. |
| Static CG gallery | Index, difference sheets, full images, navigation and partial unlock state. The R12 gallery replay matched independent decodes for all 261 images. R19 sampled the second full image of the first group. |

Investigation hotspots, later story branches, general MES execution, animated CG, Scene and Music modes, and full native save round-trips are still open. Windows is the tested host for this baseline. See the [adapter contract](../../crates/crysirror-silky/README.md) and [outstanding work](../../crates/crysirror-silky/SATD.md).

## Portrait milestones

| Stage | Change and evidence |
| --- | --- |
| Initial integration | Story and Viewer preserve authored action and expression order, evaluate the nested eye clock and advance the idle pose while waiting for input. DXT5 textures use the shared BC3 decoder. |
| Fixed-clock and SDK comparisons | Control writes are published on an update. Parallel difference tracks coexist with the fading action. Child meshes inherit owner-space deformation. Anchors drive secondary motion and a displayed pose consumes the appropriate generation of pendulum outputs. |
| Mask and geometry work through R15 | Fractional mask coverage preserves intermediate eyelid edges. Subdivision follows the active deformer. One-shot and repeated timeline targets, pendulum feedback and the quiet-output boundary have separate regressions. |
| R16–R18 | The portrait uses stored-channel composition against the scene and modulate-2x vertex colour. Descendants of a textured mesh use its resolved domain. An ordered 001 → 008 half-blink reproduced the previous displacement with matching eye-controller values. The R18 comparison found zero pixels above 16 RGB levels in the fixed eye rectangle across the 23 sampled updates. |
| R19 | A continuing portrait consumes the full elapsed host interval, including a 250 ms frame. A model change or animation restart begins with zero elapsed time. A backward clock saturates to zero. The focused timer regression exercises these cases. |

For a fixed-clock comparison, supply a privately prepared model to both the native reference probe and the shared wgpu example. Use the same JSON plan, ordered action changes and canvas region. Record the controller values and compare coverage, vertices and pixels at matching updates. Original-window captures have independent clocks. The 48-model × 180-action test checks structural coverage, while original-window parity is limited to sampled actions and expressions. Instructions and stage measurements are in the [probe guide](../../tools/emote-parity/README.md) and the [portrait validation record](silky-kimaten-portrait-parity-2026-12-01.md).

## Replaying the owner checkpoints

Start the release desktop player with `play`, the installed patch executable and an isolated `--data-dir`. With a copy of the acceptance state, open the title, restore slot 001 at corridor dialogue 82, select blue checked costume and first expression in Anne Viewer for actions 008 and 164, then open the first CG group and advance to its second image. The local acceptance archive retains the input tracks, expected state and images. The five automated replays use offscreen output with audio muted. Earlier opening validation includes a separate Windows audio check.

For the structural suite, set `KIMATEN_PORTRAIT_MODELS` to the owner's 48 prepared local models. Run `cargo test --release --locked -p crysirror-silky --lib -- --include-ignored`. The ordinary long-frame regression can also run independently without these fixtures. Regenerate the public API with `cargo run --release --locked -p crysirror-engine --example api_reference`.

## Windows baseline verification

Both the acceptance build directory and an empty Cargo target directory built the locked release desktop player with release LTO disabled and 16 codegen units. The first retained the acceptance digest above. The clean build produced SHA-256 `5a6384c8691b88bdfc43857f8bbb5ec4eaca67f5db7ad472dc0c93ad3e731a0e`. Both files were 239,350,784 bytes. The PE link timestamp and raw section hashes differed. The exact cause of the binary layout difference was not isolated.

Each executable passed all five offscreen replays through the installed patch entry using separate save copies. The title and CG RGB images matched the acceptance capture exactly. The corridor and Viewer restored the expected dialogue, model, costume, expression and action as applicable. Animated captures varied between runs, including runs of the identical acceptance binary.

| Release check | Result |
| --- | --- |
| Silky with local models | 29 passed, including the long-frame regression and all 8,640 structural model/action cases. |
| E-mote codec library | 124 passed and two failed. A separate build of the base commit reproduced both failures with the same assertions. |
| Puppet and Eluna libraries and integration tests | 35 passed, one external-fixture test ignored. |
| Scene library and selected integration tests | 108 library tests passed and one failed. The same test failed on the base commit. All 12 canvas subtree and dynamic puppet integration tests passed. |
| wgpu on the Windows GPU | The 20 canvas snapshot cases and one frame-history case passed when run explicitly, including fractional coverage clearing, masked Darken and stored-channel composition. |
| Siglus E-mote selection | 13 passed, four ignored. Siglus consumes the shared mesh vertex evaluation. CatSystem2, RFVP and VFX frame construction retains the previous colour and mask defaults. |
| Image coverage | 47 ARC image tests passed, three ignored. The three block decoder tests and the stored-channel alpha regression passed. |
| Comparison tooling | The Rust `emote_trace` example built. All four Python comparison tests passed. |
| Generated API | Eight API documentation tests passed. The regenerated reference and JSON matched the acceptance source snapshot byte for byte. The generated TypeScript declarations matched the base Git blob byte for byte. The public fingerprint is `e7752af42e5787e2`. |

The known codec failures are `timeline_hold_markers_do_not_pollute_authored_ranges` (0 against 3) and `builds_single_cell_strip` (UV 0.099999994 against 0.1). Scene's `menu_collision_leaves_ui_journal_and_clock_uncommitted` also fails in the base checkout. The image `effects` integration target fails to compile in both trees because two test initializers lack `ImageTransition.rule_table`. The baseline preserves these tests and their assertions.

Release checks passed for RFVP, VFX and CatSystem2 with the launcher's `runtime` feature. A separate CatSystem2 check without that feature produced the same 25 compiler diagnostics on the base commit and R19.

For the next portrait comparison, retain the initial action and wait duration as well as the target action. A settled eye, the intermediate eyelid during 001 → 008, and the head turn on 161/164 exercise different parts of the rendering and time paths.
