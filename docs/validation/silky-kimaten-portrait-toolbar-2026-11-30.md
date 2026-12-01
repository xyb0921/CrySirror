# Kimagure Temptation story portraits and message controls

Windows x64 release build, launched through the Silky profile for `kimaten_patch.exe`. Checks used a copy of the player's manual slot 001 in a separate save root. The cursor restores zero-based message 82 of `01.MES`, in the corridor. The reference was a capture supplied from the original game. Screenshots, executable, model and saves are local verification artifacts.

## Portrait

The earlier renderer placed cropped mesh sprites at a shared center. The sampled left and right iris icons have different authored pivots. Restoring those pivots positions both pupils against their eyelids. A second correction resolves a nested draw through its own motion instance to the white-eye stencil. The resolved owner supplies the mask source used by the existing GPU puppet pass.

The opening script supplies separate pose, difference and following idle cues. The Silky adapter advances the model during dialogue waits and starts the following track at the pose duration. The eye comparison uses a settled frame. Timing checks sample the portrait above the dialogue box in a single run with no input after the load confirmation.

The second costume uses a PSB v4 extra-resource reference for skirt deformation. The same index in the regular resource table identifies texture data. Reading the regular entry produced a non-finite Bézier coordinate during idle. The codec now follows the resource reference type. A local probe sampled 2,000 updates of the second costume's idle sequence after the change.

The delivered player remained on message 82 for a 2,560-frame replay. Within the 650×480 portrait region above the dialogue box, captures at frames 1,750, 2,100 and 2,450 changed by 173,023 and 171,851 pixels between successive samples. A separate Ctrl replay from the same slot stopped on message 123, displayed the second costume and continued idle through frame 1,450. Holding Ctrl on another run reached the first investigation wait after message 141. Model prefetch, slot I/O and read-marker persistence share one worker with capacity for all three outstanding jobs.

## Message controls

The thirteen cells use the installed message atlas. The opening locks the investigation notebook. A separate close control hides the message window. Read markers are persisted per message; restoring slot 001 alone does not mark messages 0–81 as read. Quick save rotates ten cursors independently of manual slots.

The release replay exercises manual save and load screens, quick save and load across processes, quick history selection, voiced-line repeat and stop, replay from history, jump to the next unread line, read skip, all skip, auto, settings, fold and message visibility. Audio checks use preparation and playback state with headless output. Manual audio-device listening and later investigation interactions are outside this run.

## Test baseline

The Silky and puppet bridge library suites pass 24 tests, with one existing ignored puppet test. The codec passes 100 tests, including both new regressions for an off-center mesh and for extra and regular resources sharing the same numeric index. Its two failures, `timeline_hold_markers_do_not_pollute_authored_ranges` and `builds_single_cell_strip`, also fail in a clean codec checkout of `83ddbe5a`.
