# Installed Kimaten dynamic CG playback

The normal desktop `play` entry uses the owner's installation. In the title
bonus menu, control 257 enters scene selection. The adapter reads
`SCMODE.AREA`, the module dispatch in `SCMODE.MES`, and the eight native
unlock IDs at PE RVA 0x16e990 (3101–3108). The native selector reads one
byte per ID. In the reviewed 14848-byte system record they start at 0xfc9.
Setting only the fourth byte in a private copy left only that tile identical
to the completed gallery. Clicking a locked tile stayed in the selector.

Selecting the second row's first tile runs `KI_SCENE_04.MES`. Group 48
loads `HG010800_0` at body PC 0x165, changes its difference at 0x1c1, main
at 0x216 and presents it at 0x256. The original object's main table was
`sub`; the difference table was `h00` through `h04`. The first message
begins at 0x55a. The original loader negates and truncates the center of
the four character-profile pixel bounds. Here the center is (-0.5, -61)
and the observed placement is (0, 61). Dynamic playback uses the common
Eluna player and Puppet renderer. With CG animation disabled, the script's
first still is `silky/layer/HG010800_00.AKB`.

## Windows observations

* The installed original and a Windows Release stage player reached the
  fourth recall by title-menu input. The private native capture spans 3.0 s
  and 165 captured frames. The CS desktop capture spans 5.0 s and 275
  captured frames. The two clips record independent clocks.
* Offscreen replays use the same ordinary `play` path. They reach message 0
  (main 0, difference 0), then message 10 at PC 0xf57 with difference 1.
  The player prepares the native voice and BGM. Separate replays cover
  disabled CG animation, returning to scene selection and reentering at
  message 0. Native Escape and right click request confirmation before
  returning. The original system XML stores its confirmation preference
  in dialog 07. Closing the original recall released the active CG object.
* A 25-sample early desktop run shows increasing driver reservations. A later
  uninterrupted 87.7 s interval has constant process private bytes, working
  set, dedicated GPU and shared GPU reservations. On exit, private bytes
  fall from 1017925632 to 883761152; the driver retains most of the GPU
  reservation. Further runs must distinguish allocation reuse from live
  textures and measure GPU duration and synchronization with device audio.

## Fourth recall voice control on Windows

The original dispatches the voice and then supplies a numeric curve through
group 40, subcommand 16. For the first two voiced messages the game loaded
44 and 224 samples respectively. During 1,003 and 2,259 observations the
curve stayed pending, with its playback flag clear and elapsed time zero.
Replaying the second voice produced the same inactive curve. Process-only
audio capture independently matched both decoded clips (10 ms envelope
correlations 0.991 and 0.997). These two messages provide evidence for
audio playback with an inactive curve. Other messages still need observation.

The voice button repeats the current message until toggled off or the
reader advances. On the second clip, the original's successive waveform
starts were 3,750–3,760 ms apart. The stage player's intervals were
3,718–3,720 ms for the same 3,719 ms source when repeats used mixer looping.
The native toolbar writes the repeat setting at 0x474dce / 0x474e06.
The message controller at 0x478629 reads it, queries the current channel
at 0x4786a1 and submits the saved filename again at 0x4786ec only when
the channel is idle. The recall player now checks pending preparations
and source playback on update before submitting another one-shot. Toggling
repeat during an active line leaves that clip in flight. Audible restart
intervals on the new implementation still need device measurement. Timing
starts relative to the original curve load and to a desktop click have
different origins and cannot establish device latency.

Run `python tools/emote-parity/recall_voice.py PLAYER GAME FLAG000 NEW_OUTPUT`
with the fourth recall unlocked in a local system record. Each case copies
the supplied record into a separate data directory and checks normal play
after enabling repeat, disabling it, or advancing a message. The replay
validates player state and bounded source preparations. The repeat-on case
had six voice preparations, including the original scripted voice; the
mixer-loop version had two. Audible output was checked separately in both live
windows using per-process loopback.

## GPU submissions and recall resource lifetime

`python tools/emote-parity/recall_gpu.py PLAYER GAME FLAG000 NEW_OUTPUT`
replays the normal fourth-recall menu path using real WGPU offscreen
captures every 16 host updates. It stores the input, captures, timestamp
statistics and sampled lifetime changes in a private output directory.
The player keeps at most 256 resource-count transitions and reports eviction.

On the RTX 4060 Laptop GPU, the first active run had 35 measured Puppet
submissions, P50 0.509 ms and P95 1.284 ms. Final composition had 49 samples
and P95 0.235 ms. These are device duration queries at the sampled captures.
The separate desktop trace measures Present calls; the offscreen test does
not include a swap chain or audible output.

Three successive entry/exit cycles yielded seven observed resource states
including the initial menu. The four input atlases, one output, one color
target, one stencil, one fractional mask and one destination copy all fell
to zero on each exit. A second three-cycle run reentered once more and
observed the same active counts. Both runs retained every resource state
change and dropped no GPU timestamp samples. Driver memory reservations
are measured separately from these live renderer counts.

## Script bounds by scene

The adapter projects original, dialogue-bounded resource and timeline
commands. It reports the boundary where playback cannot yet continue.
The seven modules containing dynamic CG have 2,109 authored labels. Each
was also exercised from the title through the unlocked scene selector with
the installed desktop player, forced skip and explicit choice confirmation.
All seven returned to the selector with zero live puppet outputs. These
offscreen GPU routes cover completion; frame-by-frame original comparisons
are reported separately.

| Recall | Readable prefix | Outstanding behavior |
| --- | ---: | --- |
| 01 | 417 | Complete dialogue projection |
| 02 | 482 | One authored choice at index 81; the next voiced page starts at 0x7e0d |
| 03 | 241 | Complete dialogue projection; standing prologue and first dynamic CG reached through normal play |
| 04 | 181 | Menu return and resource retirement verified; hardware voice cadence measured separately |
| 05 | 229 | Complete dialogue projection |
| 06 | 0 | No dynamic CG call |
| 07 | 210 | Complete dialogue projection |
| 08 | 349 | First CG hide, static fallback and subsequent dynamic model verified in the installed script |

Group 48 selector 3 queues a hide operation and an opacity ramp. In the
reviewed executable, 0x442140 sets the endpoints to 255 and 0. The controller
at 0x4ce440 initializes the step index to 1, applies the enabled display
effect speed policy and clamps the step count to at least 1. Each call at
0x4ce080 uses signed integer interpolation and advances the index by one.
At completion 0x4ce1c0 writes the final visibility and opacity before the
CG manager releases hidden objects. Script value 32 denotes updates. During
ordinary automatic reading, the original window reached selector 3 directly
after message 123. All 31 intermediate readings matched the signed integer
sequence: 248, 240, …, 16, 8. The first-to-last intermediate interval was
532 ms, followed by zero and removal on the next update. Window frames and
independently decoded gallery stills show HG011500_22 behind the fade, then
HG011500_32 after it. Forced skip retired the object immediately. Source
updates and DXGI/D3D9 Present calls have different cadences.

The CS controller now keeps the outgoing model and its authored backdrop
for the hide steps. Message advance and the next voice wait for completion.
The real-GPU replays in `tools/emote-parity/recall_transition.py` cover steps
7 and 22, the next static message, forced skip, disabled CG and the final
hide before returning to the menu. Native incoming transitions also keep
the previous CG opaque until the new object has finished fading in.

Two original replacement sequences reported 31 intermediate readings each.
The new object followed the 32-update integer ramp from 0 to 255 and the
previous object stayed visible at opacity 255. The adapter uses two shared
puppet layers during this wait. It retires the old object's textures at the
endpoint and starts the new page's speech after presentation.

In recall 03, index 205 still needs its standing model. Before label 206
(0x16ea6), the literal fade dispatch calls library 19 with mode 1 at
0x16d14. Library 20's outgoing arm calls the CG dismissal and library 38
before the script presents the close-up. The incoming arm jumps past those
calls. The former straight-line projection kept the actor over the new AKB.
With CG animation disabled, an installed-player replay from 205 to 206 now
has zero live puppet targets. Its 1280 by 505 area above the message box
matches the independently decoded AKB in every RGB channel. The old player
differed in 221,487 pixels of that same rectangle.

Recall 02 registers one selectable text block and calls library 8. Forced
skip in the original window stopped on that choice and continued after
selection. The controller displays the option over the preceding dialogue,
waits for a selection, and resumes at the following authored label. Other
choice dispatch shapes retain an explicit unsupported boundary. The replay
cases are in `tools/emote-parity/recall_controls.py`.

The third recall starts with a standing actor. Native library 7 (definition
at body PC 0x443 of the verified startup library) appends the bank suffix
to the caller's stem and writes global 8. The script appends the extension,
stores both paths in temporaries, and passes those temporaries and scale 50
to library 35. The first message at 0x50d selects the second TA20 face bank,
main 12, idle 172 and arm overlay 10. The opening and recall use the same
standing-plane controls and voice-curve reader. At message index 23 the new
CG starts with its own scale and track state. In independent normal-play
offscreen replays, the first message kept its actor with CG animation
disabled. At index 23, the enabled route published HG010700_0 (main 1,
difference 0) and the disabled route displayed HG010700_00.AKB. Standing
and CG animation settings are applied to their respective objects.

Original runtime selection of the alternative `_S` asset family and the
structural and rendering sweep are documented in the
[inventory](silky-kimaten-r21-inventory.md) and
[canvas investigation](silky-kimaten-r21-rendering.md). The formal recall
route reads the native `/E-mote/DATA` value. An imported `kimaten.xml`
in the client's save root takes priority over the installed
`save/kimaten.xml`. Both inputs are read-only. A missing setting selects
the standard resource. The original accessor at 0x4d4d90 uses a signed
base-ten conversion before the loader tests for zero. Native profile
files can contain adjacent root sections and numeric element names.

Three ordinary fourth-recall replays covered an installed nonzero value,
a scoped zero overriding it, and a negative scoped value. The published
models were HG010800_0_S, HG010800_0, and HG010800_0_S respectively.
Every run selected main 0 and difference 0. The stage before this change
chose the standard model in the first case. The dedicated native trace
executable and proprietary resources are development inputs kept outside
this repository.
