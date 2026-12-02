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
3,718–3,720 ms for the same 3,719 ms source. The cause of the repeat gap
remains open. Timing starts relative to the original curve load and to a
desktop click have different origins and cannot establish device latency.

Run `python tools/emote-parity/recall_voice.py PLAYER GAME FLAG000 NEW_OUTPUT`
with the fourth recall unlocked in a local system record. Each case copies
the supplied record into a separate data directory and checks normal play
after enabling repeat, disabling it, or advancing a message. The replay
validates player state. Audible output was checked separately in both live
windows using per-process loopback.

## Script bounds by scene

The adapter projects original, dialogue-bounded resource and timeline
commands. It reports the boundary where playback cannot yet continue.
The following are decoded page counts, not complete scene-window acceptance.

| Recall | Readable prefix | Outstanding behavior |
| --- | ---: | --- |
| 01 | 276 | Later transition |
| 02 | 81 | Dialogue branch |
| 03 | 0 | Standing-model prologue before the first CG |
| 04 | 181 | All message labels parsed; full ending, audio and timing remain under review |
| 05 | 229 | All message labels parsed; continuous window behavior unverified |
| 06 | 0 | No dynamic CG call |
| 07 | 188 | Later transition |
| 08 | 124 | Later transition |

Original runtime selection of the alternative `_S` asset family and the
structural and rendering sweep are documented in the
[inventory](silky-kimaten-r21-inventory.md) and
[canvas investigation](silky-kimaten-r21-rendering.md). The formal recall
route currently uses the default resource setting. The dedicated native
trace executable and proprietary resources are development inputs kept
outside this repository.
