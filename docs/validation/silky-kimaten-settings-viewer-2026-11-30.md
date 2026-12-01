# Kimaten patch settings and Anne Viewer on Windows, 2026-11-30

## Entry points and coverage

The release player opened the installed `kimaten_patch.exe` profile. All automated runs used independent copies of the scoped save data. The native reference used the installed game's original player and a separate save directory. No game resources or captures accompany the source.

| Route | Observed behavior |
| --- | --- |
| Title → settings → System / Sound | The pages use the original 46 system and 31 sound hit regions. Changing animation, effects, right-click assignment, confirmation, sound and window settings then leaving the page persisted preferences. A separate player process reloaded them. Resetting each tab restored its defaults. |
| Title → おまけ → アンネViewer | Costume, model view, stance, expression, blush, action list, scrolling, zoom, hide/show and return were exercised. Expression 9 loaded the second bank. Scrolling exposed the last of the 180 listed actions. |
| Load → slot 001 → idle | At the same opening dialogue, frames 600 and 700 had zero differing pixels in the sampled portrait region with standing animation disabled and 141,708 with it enabled. Both runs stayed on the same message. |

## Eye motion comparison

Both players used the same costume (00), A view, first expression, action 001 and zoom at 28% of slider travel. The native player was captured for 9.17 seconds. The deterministic CrySirror replay was sampled every 32 ms over 6.34 seconds of the simulation. Blinks run on the respective player's clock. The comparison aligns the opening and closing phases within a blink. It does not measure desktop frame delivery or input latency.

Two distinct errors kept the eyes open in the earlier build. Indexing an alphabetically sorted map selected the wrong difference timeline and fixed the eye control outside its automatic blink range. Preserving authored order allowed the controller to change, but the rendered eye still stayed open. The nested eye motion has its own parameterized clock. Its eyelid and sclera layers have a null local parameter and must inherit that clock. In the corrected replay the same blink advances both the eyelid icon and the sclera mask. Successive frames in both players now show open, closing, closed and reopening eyes. In the strongest closure a pale band above the lashes remains more visible in CrySirror. Exact lid appearance and full rendering parity remain open.

## Scope and checks

The System and Sound controls are editable. The opening exercises reading, animation, window and playback settings. Choice continuation and autosave, animated CG, save initialization/deletion and returning to replay selection require game flows beyond this profile. Other bonus modes, playback for every costume/action combination, native save exchange and other platforms were outside this run.

The offline Windows release build succeeded. The Silky suite passed 12 tests. The puppet suite passed 15 tests and reported one ignored. The E-mote codec library passed 102 tests, including source-order and parameterized-clock cases. The two failures also occurred in the pre-change baseline: `timeline_hold_markers_do_not_pollute_authored_ranges` and `builds_single_cell_strip`. Desktop manual acceptance is separate from these replays.
