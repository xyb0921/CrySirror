# Kimagure Temptation standing portraits on the R20 integration

The [R20-A Windows regression](silky-kimaten-r20-a.md) ends at
`f712dc7a`. B compares the integrated desktop player, the installed
Windows game and the owner's independent E-mote driver. Fixed-clock tests
use one prepared model and command sequence on both sides. Window captures
use a 1280 × 720 client and fixed logical rectangles. Temporal matching
is reported separately from elapsed-time comparisons. No image translation,
eye registration or spatial warping is applied.

## Windows SDK clock

The original title converts an integer timer difference to motion ticks
with one single-precision multiply by `0.06f`. Siglus has its own
`ms * 60 / 1000` conversion. An 18 ms update rounds one ULP higher
through the second expression. In a 16-tick blink, substeps from
17, 18 and 19 ms then exhaust the closed-eye hold one substep early.
The isolated regression first failed on the old production conversion.
Commit `251aab91` gives Silky and its parity probe the Windows SDK
conversion. Both clock profiles reuse the same pose evaluation,
publication and version update, including an explicit zero-duration update.

The original game's D3D9 provider captured 1,396 paired Present events
in one ordinary Viewer recording. A continuous 8,063 ms slice comprised
478 presentations. The physical selections of displayed actions 161–164
map to SDK indices 163–166. Commit `0771ea04` lets both probes consume
the same recorded sequence of integer timestamps. The slice began during
an existing action 008. For the experiment both drivers started from the
same fresh 008 configuration, and each selection was placed before the
first sampled Present after button-down. This deliberately controlled
test does not recover the original player's prior physics state, its
dispatch edge or the exact intervals passed to its SDK.

With the blink interval fixed in a private model, the old conversion
differed from the original driver on `face_eye_open` in 101 of 482 samples.
Feeding the old CS rounding to the original driver reproduced those
values. With the native rounding all 482 samples agreed on public
controllers and timeline weights. The 25 eye images had a maximum
channel difference of 5. The synthetic schedule containing zero, 100,
250 and 500 ms steps also agreed at all 12 samples. The first narrow
reproducer needed only four updates: 585, 17, 18 and 19 ms. A second
version used 250, 250, 79, 17, 18 and 19 ms. These are clock controls;
a matching trajectory here does not certify live window timing.

## Mask, sampling and geometry

A retained D3D9 draw permitted a separate native mask and atlas check.
On frame 30 at 500 ms, all 37 reported variables agreed. Draw 1419
sampled the right eye from a 2048 × 2048 atlas. The bound native atlas
and decoded CS atlas differed by at most 1 per RGBA channel across the
whole atlas and the 55 × 73 eye rectangle. In the unchanged
(585,165)–(780,290) eye region, RGB MAE was 0.196, maximum channel
difference was 5, and no pixel exceeded 16. The native mask contained
120 partially covered pixels at 51 levels, with RGB MAE 0.303 on those
pixels. The six-bit green mask channel and the eight-bit coverage target
have different quantization.

All 64 draw groups matched by UV on this frame. Sixty-three matched at every
vertex. On the one different stencil topology (24 native vertices,
4 CS vertices), the affine bound was 0.000111 logical pixels. The right
eye matched all 140 vertices, with a maximum distance of 0.000063 px.
This supplements the previous 48-rig comparison with 13 unequal
subdivision groups. Different triangulations alone do not justify
altering the model deformation.

A separate costume and face-bank probe (`TA40_H0813`) found one reproducible
raster edge outside the eye ROI. Native draw 218 covered pixel (655,60)
on a head attachment, while R19 and R20 left it transparent. The
corresponding triangles and their three vertices matched by UV. At that
pixel, rounding vertices to a 1/256 grid placed their centres on opposite
sides of the edge. This is consistent with the observed single-pixel
coverage difference. The hardware's internal rounding mode was not
measured. R19 and the integration matched each other across all 27
images in that fixture.

## Viewer action input

In the original Viewer the action row turns yellow on mouse-down,
and the previous action continues until mouse-up. In two holds of approximately 750 ms, the original kept the preceding motion until release. The earlier integration began the new motion before release. The pressed row remained
the target when dragging to a different row, outside the list, or away
and back. Independent body-ROI comparisons with a direct selection
confirmed the action actually played. Selecting another row changes
the glyph colour to RGB (255,255,0); the underlying row background
stays the same.

Commit `82b8418e` separates the pressed row from the playing action,
updates the highlight immediately and starts the initially latched
action once on release. A complete tap delivered in one input sample
still activates the row. Releasing a repeated selection restarts that
same action. The old implementation failed the press-only regression;
the updated release Silky suite passed 30/30, including the local
48 × 180 structural matrix.

On a common body ROI and an eight-level motion threshold, the original crossed
the threshold 114–144 ms after release on short holds and 136–141 ms on
long holds. On the input-fixed build the corresponding ranges were 159 ms
and 155–160 ms. The old pose kept moving in both windows during a hold.
Short and long holds did not confer approximately 650 ms of extra playback
on the new action. Mouse-edge and window presentation latency are distinct.

Runs after the rounding fix repeated the 180 action samples, 180 additional
eye phases, 48 rig samples and 336 expressions (744 images). All CS PNGs
matched their earlier CS counterparts, and all sampled controllers/weights
matched the saved native references. Maximum fixed eye-phase channel error
was 6. Repeating the measured Present cadence with command placement at
the observed release edges also matched controllers and weights in all
482 controlled-blink samples (25 images, maximum eye-channel error 5).
Ordinary unmodified models draw independent random blink intervals, so
matching controller trajectories is evaluated separately from matching
an independent random onset.

## Active long frames

The normal Windows `play` path uses a monotonic host clock. Frame-limited
runs explicitly select a fixed 16 ms step. Original D3D9 Present and
desktop DXGI Present were measured for the process under test. Neither
provider directly reports the proprietary SDK's Update or Draw arguments.
The original game's active object scheduler reads a Windows millisecond
clock, subtracts its previous reading and multiplies that elapsed interval
by the single-precision SDK conversion constant.

A controlled long frame made the elapsed-time behavior distinguishable.
After action 008, both paths selected 164; the private original game
process then paused for 838 ms shortly after release. The first recovery
frame was compared with two independently generated native-driver poses
on a fixed body region. On 28,368 opaque discriminating pixels it had
MAE 3.51 against the full interval and 49.60 against the 250 ms
alternative. Its own uninterrupted trajectory gave a best effective shift
of about 820 ms in multiple post-resume windows. The input-fixed CS
before the clock change preferred about 240 ms. In the 80–700 ms
post-resume range its own 250 ms and full-interval trajectories scored
17.14 and 40.85 respectively.

Commit `65e3416e` maintains an active presentation clock for realtime
desktop visuals. Simulation retains its 250 ms guard, and deterministic
or headless hosts default to logical time. Silky uses presentation time
for portrait playback. Continuing portraits retain unconsumed cosmetic
animation time beyond the per-visit work budget. Explicit lifecycle
reanchors and successful restores reset the appropriate clock baseline.

## Story posture and model placement

The original and the integration were independently played from New Game
to the same corridor messages. At 82, the original kept one hand on the
hip. The earlier integration left both arms down, including with standing
animation disabled. The independently decoded background matched both
frames. Recovering the native selector calls resolved a story-state error
that the R19-versus-R20 regression could not expose.

| Native standing operation | Meaning in the opening profile |
| --- | --- |
| Library 35, via library 36 and graphics category 40 / kind 0 | Create the two expression banks. The initial face is f00, with the corresponding no-blush track. |
| Kind 1 | Plane, blush and face. Faces below 8 select the first bank. In the second bank the face index is reduced by 7. Blush uses a bank-specific difference index. |
| Kind 14 | Select arms in each model's difference table. Arm variant 2 selects a02 at index 12 in TA00_H0007. The same variant in the second bank is index 11. |
| Kind 15 | Start the raw main timeline and clear the previous idle request. A new MES command can reissue the same numeric selection. |
| Kind 13 | Store the raw pending idle. After Progress the native standing object starts it only if the current main is absent or no longer playing. |

In particular, querying the independent original driver for main index 31,
o2_001, still returned it as active after 600 updates. An expiry estimated
from the nominal motion duration would incorrectly switch to idle 168.
The regression exercises the real model and verifies that the idle stays
queued and that it is consumed once the main has been stopped.

The original creation code uses a scaled vertical pivot. Both supported
story model types (TA00 and TB00) resolve to x = 0 and y = 175 at the
authored 50 percent scale. Each child receives that same translation
before its D3D9 WORLD transform. The older story adapter used y = 180.
Commit `a041417e` applies the native pivot, tracks the arm and blush slots
independently, selects the correct face bank and follows the native idle
transition. A synthetic MES regression on the pre-fix source selected
face 2 when it received an arm-2 command. The fixed regression preserves
face 0 and checks both banks, independent arms, blush and main requests.

The original game's visible sequence at messages 74–82, 83 and 84–85 is
respectively hand on hip (a02), hand up (a01), and arms down (a00).
The corrected player reproduced those changes when played forward from
New Game. Both original slots 80 and 82 were reloaded in separate original
game processes for comparison, and the corrected player was also tested
from its supported corridor reading slot. Original save files, photos and
video remain private.

Four controlled reference reconstructions crossed the native/older
coordinate with the true-main/assumed-duration policies. At 82 the median
body MAE on the predetermined sample grid went from 26.93 (both earlier
choices) to 6.87 (native pivot and still-running main). Choosing the phase
solely from the body and scoring a disjoint face region gave approximately
1.0 body MAE and 0.3 face MAE in the best matching reference sample.
This tests the placement and controller interpretation independently of the
unsynchronized time at which a game screenshot was taken. It leaves the
separate assessment of actual continuous window behavior intact.

## Differential coverage of the remaining eye and speech samples

At message 85, a reference frame chosen solely by its body closely fit
the neck, mouth and the rest of the face. The original still had closed
eyes while that reference sample had open eyes. An eye-only intervention
on the same native body frame reduced right-eye RGB MAE from 24.14 to
1.14 and left-eye MAE from 21.46 to 1.24. The mouth error stayed at 0.81.
In a continuous original sample, a body phase fitted independently of
the eyes and a left-eye-only phase selection left right-eye median errors
of 1.35 and 1.26 on messages 84 and 85. This is causal and held-out
evidence for eyelid phase at that site. Neither eye image was displaced.

A further trial kept music and effects silent, retained character voices
and checked the isolated test PID with a Windows process-loopback meter.
Only the peak/RMS envelope was saved. The original at 1280 × 720 changed
the completed story message's arm posture at mouse-up +47 ms for a short
hold and a 721 ms hold. The test player before the story-click correction
changed posture during a long press, 671 ms before release. The next voice
was already detectable 531 ms before release in that run. These two
signals exposed an input-edge error independently of any audio-device
startup cost. The corrected dialogue wait arms on a completed-line
mouse press and advances once on release. A click consumed to reveal
unfinished text does not advance the next line on that same release.
Keyboard, toolbar and automatic navigation retain their original paths.

Commit `d638d14c` fixes this final input edge. Its release suite passed
34 tests with zero ignored, including the local matrix. A conventional
tap recorded in a single sample and keyboard advance both passed.
Switching away from the dialogue cancels a pending mouse release.

The voice-only experiment used independent private saves, actual music
and effect muting, an already-started audio endpoint and normal physical
input. Both captures were checked at exactly 1280 × 720. An earlier
original recording was at 1920 × 1080 and was excluded from picture
comparisons. The final player changed the story's arm posture 45 ms and
44 ms after release in the short- and long-hold trials, compared with
47 ms in each original trial. For the approximately 714 ms hold the
candidate's isolated session meter first crossed the voice threshold
188 ms after release. It had crossed 531 ms before release in the
pre-fix test player.

A continuous 82→83→84→85 run used identical input coordinates, event
order and elapsed intervals. The third click followed the second by
8,201 ms on both hosts. Motion 56 starts at the 83→84 transition and
continues through 85. With time measured from that common main-cue edge,
strict median face/body MAE was 3.27/2.35 at 84 and 2.60/1.79 at 85.
Before correcting the mouse edge it was 13.91/11.06 and 13.14/10.94.
A single temporal offset chosen solely on training body frames was −10 ms
in the final run. On separate frames the corresponding face medians were
2.49 and 1.48. Image coordinates were unchanged throughout.

Relative to the known voice waveform and authored 60 Hz mouth curve,
the visible lip curve preceded the process-output audio envelope by approximately 50–65 ms in the original and 105–115 ms in this Windows player. The additional approximately 40–55 ms
is an observed difference between source-driven visuals and process
output. Both applications' voice waveforms fitted the source with
correlation above 0.97 in these warm windows. The test measures when
the process output and the captured image become observable. Speaker
and display hardware latency, and the original voice-channel cursor,
were not directly measured. Cold first-use audio on this system can
take longer. No fixed visual offset was fitted into the player.

## Final Windows acceptance

The locked release desktop build of `d638d14c0474c0f1b78a9887c1c3e6c94f3ecdc8`
is 265,999,872 bytes. Its SHA-256 is
`bde5a1e293d2ad114a5b6a5ba1b8ea6986aadf1b9774b8ec6b91acb714dbfebe`.
The release Silky suite passed 34/34 with the private fixtures enabled.
The final executable passed the five installed-game checkpoints, every one
of the 261 independently decoded gallery images, twelve additional
opening/settings/restore/history routes and two original-format apartment
save checks. The consumer and upstream-failure controls are listed in the
[R20-A record](silky-kimaten-r20-a.md). The final API generator and all
eight API tests passed. A final hardware test ran the original serial order
(20/20), the isolated eighteenth case (1/1) and frame history (1/1) on
the NVIDIA adapter. The recorded earlier R19 access violation remains
unexplained. It did not recur in these runs.

Three consecutive 001→008 switches produced nine independently detected
blink cycles in the original Viewer and eleven in the final Viewer.
The fixed face and whole-head panels cover closing, partial closure,
full closure, reopening and the settled pose. Review found no repeatable
displaced iris, doubled eye or white eyelid edge in these samples.
With an unmodified model the two windows could show opposite blink states
at equal elapsed time. Controlled driver tests cover the same transition
with deterministic blink timing.

| Actual window sequence | Strict median face RGB MAE | Median after bounded temporal matching |
| --- | ---: | ---: |
| Blue outfit, first expression, 001→008 | 4.36 | 1.10 |
| Action 161 | 14.41 | 5.71 |
| Action 164 | 10.66 | 4.81 |
| Re-selecting 164 | 3.38 | 0.90 |
| Glasses outfit, side view, second expression bank, blush, zoom, action 002 | 2.41 | 1.80 |

The second column uses equal elapsed time after the observed physical
release. The third uses chronological frame selection within ±120 ms on
the fixed head/upper-body region. Selection and scoring introduce no
spatial transform. An independently captured, approximately 831 ms hold
of the final process during 008→164 matched about 830 ms of its own
uninterrupted trajectory in the 80–700 ms post-resume range. The earlier
original control matched approximately 820 ms. The body was measured
outside the message panel.

Acceptance covers the supported Windows standing-portrait profile in the
Viewer and opening story. The recorded precision differences, independent
blink onsets, first-use audio delay, sampled process-output phase, and
unobserved original internal update clock delimit the result. Later game
controllers and other platform hosts have their own validation scope.
