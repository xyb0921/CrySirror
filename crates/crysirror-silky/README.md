# Silky MES

Mode: `adopt`. The `kimaten-patch-title` profile enters the title controller and plays the Kimagure Temptation opening, the first room investigation and the following café and message-window sequences. Select the reviewed `kimaten_patch.exe` with the ordinary `crysirror play` entry point. Detection reads the executable as data and mounts the installation's script, data, layer, music, voice and effect ARC archives under separate asset roots.

## Native contract

The executable's embedded startup setting names `start.mes`. MES string instruction operands used by this profile are NUL-terminated, with PCs relative to the end of the two little-endian label tables. A bounded worker checks the executable, both modules and the startup library against the reviewed revision. It resolves the startup library and next module from START at code offsets 0x3b2 and 0x700. In MAIN the background binding at 0x5d0 and atlas binding at 0x618 feed the title controller reached at the call at 0x650.

Native initialization at preferred VA 0x492890 loads `TITLE.AREA` and draws six buttons. Each little-endian record holds an ID and two corners. The native draw routine at 0x493010 uses the ID to index position and size tables. Its source Y is the base Y plus the button height times the state. Continue and Load use row 3 on a first visit. The adapter reads the tables from the user's PE and checks their geometry against the AREA and image dimensions. It publishes retained image layers and atlas UVs to the shared scene service. Resource indexing, LZSS, AKB decoding, rendering and physical input belong to CrySirror.

The native title update at 0x493940 staggers the six button entrances by 100 ms. After a 5000 ms hold, it chooses a different expression from cells 0, 1, 2 and 4 of `TITLEA_P.AKB`. The 447×341 expression at (602, 13) fades in at 16 alpha units per update and becomes the base for the next fade. The adapter samples the entrance and fade on the host clock at 16 ms intervals and uses shared image layers for compositing. The visual selection is random and does not reproduce the original generator's seed.

## Scope

The New Game branch in MAIN names the opening module at 0xdb0. The profile checks the module digest and decodes the four opening cards and message labels 0 through 141. Each little-endian label points to a 0x19 instruction carrying the matching big-endian message ID. The reader interprets compact hiragana, Shift-JIS, speaker operands and line breaks. It applies the visual and audio cues between successive message waits to the next page. At the end of this segment, label 142 enters the room controller. Its first input wait displays the native room-action artwork for 「見る・調べる」. The room uses the MES interpreter for action and hotspot dispatch, event flags, library waits and the café transfer. See the [room contract](ROOM_MES.md) and [desktop route evidence](../../docs/validation/silky-kimaten-r22-room-route.md) and [message-window and cut-in validation](../../docs/validation/silky-kimaten-r23-message-window.md).

Library 13 selects the music track. Native syscall groups 15, 16 and 18 control music stops, effects and speech. The profile routes those resources through shared audio with separate music, speech and authored effect lanes. Restoring a reading position reconstructs its background, music, active character and current voice. A one-shot effect that led into that line plays on forward traversal only.

Library 35 selects the character view and authored scale. The shared Eluna puppet service decodes the E-mote model and plays its indexed main pose and difference expression. The adapter samples the authored mouth curve at 60 Hz against the voice playback cursor. The two observed views are prepared on a bounded worker and cached per session. Backgrounds, portraits and messages are presented as separate shared layers.

The two expression banks have separate face, arm and blush tracks. In the
opening MES, library 35 supplies both model names. Graphic subcommand 1
selects the bank and its face and blush, while 14 sets the arm posture in
each bank. For example, the corridor hand-on-hip posture is arm variant 2,
index 12 in the first model's difference table. Subcommand 15 starts a
main timeline and clears any pending idle. Subcommand 13 queues its raw
idle index. After each SDK update, the adapter queries whether the main
timeline is still playing before starting that idle. These controls and
the scaled model pivot are reconstructed when a reading slot is restored.

In the Anne Viewer, pressing an action selects its label. Releasing the
button starts the originally pressed action, even after dragging outside
the list. Selecting the same action again restarts it. Both story and
Viewer feed the Windows SDK's single-precision millisecond conversion
from the host presentation clock.

A press reveals unfinished text. On a completed line the mouse release advances the story and starts the next voice. Enter and Space also advance a completed line. Ctrl respects the read-only skip preference. The story toolbar supports manual and quick saves, voice repeat, jump to unread, message history with voice playback, auto, both skip modes, settings and folding. The investigation notebook becomes available later in the original game and is disabled during this opening. Read markers and the ten latest quick cursors use separate versioned files in the scoped save root. Reading a later manual slot leaves earlier unread text eligible for a jump stop. The title and story gear open settings. The original manual's chapters 03 to 05 describe these controls.

During a dialogue wait, the portrait advances on the player clock. The reviewed scenes carry an indexed pose and an optional following idle timeline. The mask and icon geometry for the eyes are resolved by the shared E-mote bridge and codec. [Windows portrait and toolbar validation](../../docs/validation/silky-kimaten-portrait-toolbar-2026-11-30.md)

**Slots.** Save and Load expose slots 001 through 008. The first 28 messages support the reviewed 103-byte apartment record in `SaveDataNNN.dat`. Four zero bytes mean empty. The record identifies the background and module and stores the message ID at byte 83. Later messages use a separate versioned CrySirror cursor scoped to this module. The reader validates the cursor signature and range and reconstructs the scene from the reviewed script. The original player's other slot layouts and its FLAG, sel, thm, automatic slots and resume data remain outside this profile. The save worker uses atomic writes and validates a selected record before publishing a restore.

Primary behavior evidence comes from the locally installed executable, scripts and area table. [The MES format tool](https://github.com/TesterTesterov/mesScriptAsseAndDisassembler/blob/e7301f1b9ff1be15084594b6b4fdbf7c0f72ba41/silky_mes.py) provides an independent reference for the container and operand layout. The workspace includes no game assets.

### Settings and Anne Viewer

The System and Sound pages read the patch's CONFIG00 and CONFIG01 hit regions. The player stores preferences under the client save root, including text and skip timing, auto play, confirmation dialogs, right-click assignment, window tint and opacity, animation preferences, four mixer controls and six character voice controls. Older reading preferences are upgraded on load. The reset button restores the active tab. Choice, E-mote CG and replay-scene policies require the corresponding controllers to exercise their effects.

Open おまけ on the title screen and choose アンネViewer. The viewer uses the story puppet service. Suits seen in the supported opening and the viewer's release button determine the selectable costumes. The patch supplies twelve costumes, two model views with three stances each, fourteen expressions, a blush toggle and 180 action entries. The model changes to the secondary expression bank at the ninth expression. The star hides the controls, a click restores them and the arrow returns to the bonus menu. The shared model retains authored timeline order separately for action and difference indices.

[Windows settings, viewer and eye motion validation](../../docs/validation/silky-kimaten-settings-viewer-2026-11-30.md)

Silky crossfades primary portrait actions and plays expression, stance and blush as independent parallel tracks. The E-mote model supplies the immediate-variable table and deformation domains. Story playback and the viewer share their evaluation. [Standing portrait and action-switch validation](../../docs/validation/silky-kimaten-portrait-parity-2026-12-01.md)

[Windows title validation](../../docs/validation/silky-kimaten-title-2026-11-30.md)

[Windows opening and save validation](../../docs/validation/silky-kimaten-opening-2026-11-30.md)

[Story, audio and first investigation validation](../../docs/validation/silky-kimaten-investigation-2026-11-30.md)

### CG gallery

Choose おまけ → CGモード on the title screen. Select a group, then a variant to open its full-size image. Arrow keys move between thumbnail cells and controls. Enter opens the focused cell. In full view, Left and Right step through unlocked images in catalogue order, including across groups. A left click also advances. Right click or Esc returns to the variant sheet, the index and then the bonus menu. Use the wheel or the page buttons to change pages.

The reviewed `kimaten_patch.exe` supplies the group and variant tables. The adapter reads the CG bitset from a copy of the Japanese edition's `FLAG000` in the scoped save directory and includes event backgrounds encountered in the supported opening. On an empty save, the gallery's 解放 button opens a confirmation. Acceptance writes a separate atomic marker in the scoped save directory. Gallery assets are requested from the installed game's layer archive.

[Dynamic CG recall coverage](../../docs/validation/silky-kimaten-r21-recall.md) documents the group-48 playback path, scoped original assets, Windows observations and remaining script boundaries.

The [local recall review tool](../../tools/emote-parity/start_recall.ps1) starts
the same desktop player at a selected authored message. It places a numeric
checkpoint in a separate client cache. The session reports its origin in
`local_review_entry`. Message input, sound, resource selection and returning
to the scene menu use the normal controller. The tool does not modify native
unlock flags. Title-menu testing uses a data directory without this marker.
