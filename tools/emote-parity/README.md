# Fixed-clock E-mote portrait comparison

The CS probe also accepts `--profile-animation`. It measures the SDK update
and the construction of the canvas mesh on every positive-time frame.
`animation-profile.json` contains CPU durations from the bounded engine
profiler. These spans exclude presentation and capture readback. For actual
window timing use the desktop player's `play --profile FILE` option.
With this option the renderer samples `gpu:puppet` for the intermediate
puppet submission and `gpu:frame` for the final composition submission.
Both reuse the bounded query pool. The renderer report includes a `puppets` object
with referenced sources, output textures, color and stencil targets, mask
targets and destination copies. The counts describe engine-owned resources;
driver reservations can remain after the last puppet has exited.

Both probes accept a prepared PSB, a JSON plan and a **new** output directory.
The native reference uses the owner's Windows FreeMote ViewerMirror v0.4.4.3
installation with its working x64 E-mote driver. The CS example uses
`ElunaPuppet`, the shared Puppet canvas and the wgpu renderer.

1. Compile `NativeTrace.cs` with the x64 .NET Framework C# compiler referencing
   the reference tool's `FreeMote.NET.dll`, `FreeMote.dll`, `FreeMote.Psb.dll`, `Newtonsoft.Json.dll`
   and `System.Windows.Forms.dll`. Put the private probe beside
   `ViewerMirrorRenderTest.exe`, with the same assembly search paths/configuration.
2. Run `NativeTrace.exe --prepare original.psb prepared.psb` once. Feed the exact
   same prepared file to both programs. The preparation uses the reference tool's
   PSB normalization. Keep game files, the driver and captures outside the repository.
3. Build `cargo build --release -p crysirror-wgpu --example emote_trace`.
   A Python environment with Pillow and NumPy can run the comparison:

       python tools/emote-parity/compare.py tools/emote-parity/blue-action-008.json PATH/NativeTrace.exe PATH/emote_trace.exe new-report --model prepared.psb --region 585 165 780 290

The sample plan uses the blue checked front-view model with expression 1. Timeline
indices are zero based. `action` selects a main timeline with the viewer's 24-tick
fade. `stop_previous` requests immediate release. `overlays` replaces the parallel
difference timelines. Each step can set variables, player coordinates and scale.
The native reference accepts an optional unsigned `packed_color` on a step
and records the driver's colour readback with its samples. The input order is
`0xRRGGBBAA`. For colour comparisons, run the same motion with the same
positive-time updates after each change. A capture before the next publication
can still show the previous colour.

Optional `physics_scale` sets all three secondary-motion output gains; an omitted
value preserves the driver defaults. `read_variables` requests the native getters
for named outputs, including hidden physics channels missing from enumeration.
The report retains both values and records an absent CS value as null.

To measure the authored attachment movement in isolation, run
`NativeTrace.exe --observe-hair prepared.psb observer.psb hair_UD_front`.
Use a new output file and supply it to both probes with `pendulum-quiet.json`.
The fixture retains the attachment, initial bob positions and output gains.
It clears the initial velocities, spring, gravity, bend volume and vertical
feedback on the selected two-bob controller. The plan leaves wind off.
The tiny translations exercise the quiet-output boundary. Read all three
channels together to distinguish group suppression from component rounding.
Use the original prepared input for comparisons of the unmodified dynamics.

A plan may supply `background_rgba` as four stored bytes. Omission clears
to transparent black in both probes. To exercise other colours, use
`reference_clear.py ORIGINAL/CanvasTextureParityDiagnostics.cs NEW_COPY.cs`.
Build the private ViewerMirror project with the generated file in place of the
original capture source, then put NativeTrace beside that private build.
The extra capture entry accepts the D3D9 clear colour and keeps the original
render, readback and PNG path. Use an opaque and a translucent clear in
addition to transparent black to check both RGB blending and destination alpha.

Both probes advance by the same integer millisecond differences of
`floor(tick * 1000 / 60)`. Set the optional positive integer `tick_ms` to test a
constant host update interval. For example, `pendulum-step.json` translates an
otherwise resting blue front-view model by 20 logical pixels and samples its
secondary motion at 24 ms intervals. Frame zero applies the step's controls before any time
elapses. PNG captures use the original 1280 × 720 canvas, with a single fixed
region for color metrics. Each CS PNG has a JSON mesh, draw order, UV and mask
snapshot. Comparing two existing trace directories omits the executable and
model hash attestations that are available with `--model`.

For measured or uneven intervals, supply `update_times_ms` in place of
`tick_ms`. Start at zero and include one nondecreasing integer timestamp for
each update across all stages. Adjacent equal timestamps issue an explicit
zero-duration update. A stage with zero frames can change controls without
advancing the schedule. Both probes log the cumulative time and the
comparison checks every requested sample against it. The synthetic
`uneven-playback.json` includes zero-, 100-, 250- and 500-ms updates during
an action change. Record how a measured schedule was obtained. Present
timestamps can be replayed as a cadence experiment. Establishing the
original animation clock requires evidence of the actual update calls.

`update_zero: true` issues one explicit zero-duration update after the stage's
commands and before sample zero. Omitting it leaves the last published image
on screen until the next scheduled update. `sdk-presentation.json` includes
construction, placement, controller and timeline writes, and repeated zero
updates following a positive step.

For a native vertex comparison, capture both runs with one command:

    python tools/emote-parity/capture_geometry.py PATH/apitrace.exe PATH/NativeTrace.exe PATH/emote_trace.exe prepared.psb tools/emote-parity/blue-action-164.json new-geometry --frame 30

The capture preserves the authored command history through the selected
stage and frame. It records one image, checks the clock, action label and
playing track set, and hashes the binaries, model, plans, native trace and
both images. This matters when the Viewer skips internal action indices.

The geometry tool checks the reference projection and compares actual z=0 vertices
with shared atlas UVs. Each group records native, CS and shared vertex counts.
`full_vertex_match` means that every vertex participated in the distance
measurement. For a partial match the maximum covers only the shared vertices.
Unmatched and ambiguous draw groups are listed separately.
For a rectangular quad paired with a subdivided mesh, `quad_affine_bound_px`
also bounds the positional difference anywhere both triangle sets cover the
same UV. It uses the actual vertex coordinates from both captures. This does
not add matched vertices to the topology count.
The native driver is a controlled reference. Gameplay, save restore, Viewer input
and original-game selection still require checks through the normal game entry.

`eye-cycle.json` drives open → closed → open before the first spontaneous blink.
Step-zero getter samples and samples following an update are kept as separate rows.
`variable-publication.json` captures both images around the next update for a
sequence of eye, head and gaze writes. Its initial frame also records whether
the freshly constructed player has ever published a drawable pose.
For the Kimaten inventory, `sweep.py actions MODELS NATIVE CS NEW_DIR` runs
all 180 displayed actions in order on the blue model. `sweep.py rigs` takes
the same arguments and prepares all 48 private models, cycling through faces,
stances and blush. Use `sweep.py expressions` with the same arguments to switch
through all eight or six expressions in each model's bank. This produces 336
fixed-clock samples across twelve costumes, two views and fourteen expressions.
It keeps the main action running during each expression change. Face indices
in the CSV are zero-based. Each sweep writes `matrix.csv` and the underlying native and CS
captures. The main index excludes four internal entries, so viewer action 164
selects index 166. These are sampled comparisons; inspect the actual reports
and the differing channels before making visual acceptance decisions.

To isolate independent blink triggers, run `NativeTrace.exe --fixed-blink
prepared.psb new-fixture.psb` and feed that fixture to both probes using
the same action sweep plan. It sets each eye controller's maximum interval
to its authored minimum. The authored close/hold/open cycle still runs.
Keep the ordinary sweep on the unmodified prepared PSB as a separate result.
Use the fixed-interval blue model with `blue-008-blink-transition.json`
to capture the complete automatic blink during action 001 → 008. The
eye region is (585,165)–(780,290). Compare each image to the image of
the same update, including the intermediate eyelid positions on closing
and reopening. To inspect the whites, shadows and their mask submissions,
pass the same plan to `capture_geometry.py` with `--stage 1 --frame 30`.
At that update the native eye getter reports 4.6875. A check restricted
to the open and fully closed frames misses this inherited mesh fault.

To sample intermediate blinks across all 180 ordered actions, run
`blink_samples.py actions/plan.json every-update.json`, then run
`NativeTrace.exe fixed-interval-model.psb every-update.json native-states`.
Run `blink_samples.py actions/plan.json partial-eyes.json --native-trace native-states`
and compare the resulting plan using the same fixed-interval model and eye
region. The tool picks the closest native eyelid position to half-open before
seeing any CS images. A stage without a partial blink uses update 12, or
its final update if shorter. The comparison records the maximum per-channel
RGB error and the number of pixels exceeding 16 levels in any RGB channel.
To check an action after prior playback, pass the sweep's `actions/plan.json`
to `capture_geometry.py`, with `--stage 163 --frame 30` for action 164
or `--stage 141 --frame 30` for action 142. This keeps earlier commands
and updates in the capture. For the earlier bend threshold crossing, set
`read_variables` to `["hair_UD_front","hair_LR_front","hair_LR_M_front"]`
and include frame 28 of stage 71 in the samples for `compare.py`.

Use `unequal-track-end.json` with the prepared front-view `TA01_H0007.PSB`
and `compare.py --model` as above, with `--region 450 40 820 440`.
The face changes after 30 updates while the same main timeline keeps playing.
Compare the weight of `g1_007` at cumulative updates 55, 56, 60, 79, 80
and 81. Its final authored body and gaze keys fall on update 80.

To measure eye edges, dump state at the native eye draw with
`d3dretrace --headless --dump-format=json -D DRAW capture.trace`. Save the
JSON and pass it to `mask_pixels.py STATE NATIVE_FRAME OLD_CS_FRAME NEW_CS_FRAME
--region X0 Y0 X1 Y1`. This reports the fixed region and isolates pixels where
the native bound mask had fractional coverage. Use the sampler and channel
actually read by the native draw. The default is sampler 1, green.

For texture and UV checks, run `emote_trace MODEL PLAN OUTPUT --textures`
in a private directory. `atlas_pixels.py STATE OUTPUT/FRAME.json PART_ID`
compares all four channels across the bound atlas and inside the part's UV
bounds. For automatic blinking, `blink_cycles.py NATIVE/trace.jsonl CS/trace.jsonl`
compares complete close/hold/reopen curves at matching update intervals and
reports each host's independent onset frames. This requires a single stage
sampled on every update.

To locate the first draw that changes a pixel, run the same plan in a new
directory with `emote_trace MODEL PLAN OUTPUT --through-part=INDEX`. The
zero-based index includes that part's color pass. Later parts keep their mesh
and mask indices so an earlier draw can still reference a mask contributor.
The output carries a `draw-prefix.json` marker. Compare these samples with
native render-target snapshots before and after the corresponding draw call.

### Interactive Kimaten recall review on Windows

Run `start_recall.ps1 -Player PLAYER -Game INSTALLED_EXE -DataDir NEW_REVIEW_DIR`
under PowerShell 7. The desktop player opens the fourth recall's first
message. Use `-Scene 3 -Message 23` for the standing-prologue-to-CG
checkpoint. Scene numbers start at 1 and messages at 0. `-PrepareOnly`
writes the local checkpoint for a later ordinary `play --data-dir` launch.

This independent test entry starts a fresh SDK instance at the chosen
authored page. It reads the original menu's module table and uses the same
recall controller, resource mounts, renderer and voice service as menu
entry. It does not simulate the input or timing history of earlier pages.
The checkpoint is confined to the review data directory's cache. Returning
to the selector shows the unlocks belonging to that directory. Use a data
directory without this checkpoint for formal title and menu validation.

`coverage_matrix.py STRUCTURAL_LOG ACTION_CSV RIG_CSV VIEWER_ACTION_JSON
VIEWER_RIG_JSON OUTPUT.csv` joins the structural inventory with the separately
sampled original-window and driver results. Empty comparison columns indicate
unsampled cases. The two sets of colour measurements use different regions and clocks.
Add `--expressions EXPRESSION_CSV` to include a separate column for the 336
expression samples. The join checks that every model has each face in its bank
exactly once.

For separately timed original-window captures, use `window_sequence.py`
with the original crop directory, an action-specific filename glob, a desktop
capture prefix, the action click frame, the last sampled desktop frame and
a new output JSON. Both recordings must use the same outfit and control
history. The input crops are (460,15)–(925,510) on the 1280 × 720 client.
Frame selection minimizes whole-crop RGB error in chronological order. The
reported face region stays fixed and the output records the selected frames.
The output measures visual agreement at nearby phases. Verifying tick timing
requires a shared animation clock.
