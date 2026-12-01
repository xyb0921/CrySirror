# Kimagure Temptation through the first investigation

Windows release player, local changes on `83ddbe5a`, using the reviewed `kimaten_patch.exe` and six archives from the installation. The reference player used a private game copy. CrySirror used an independent save root.

| Exercise | Observation |
| --- | --- |
| Native boundary | From New Game, the original player crossed the apartment prologue, character introduction and change of location. After message 141 (zero-based), it showed the empty room and the action 「見る・調べる」. The input wait occurs in label 144 at code offset 0xa3c8, before dispatch to a room hotspot. |
| CrySirror traversal | From a clean save root, held Ctrl advanced through all 142 message labels. The adapter stayed on the room-action menu with background `BG009_03.AKB`, track 1 and no active portrait. |
| Characters | The traversal loaded both E-mote views. A settled capture at message 133 and an original-player frame at the same line gave a fitted image scale of 1.002 across 119 matched inliers in the character region. The character's animated pose can differ between frames. |
| Sound | The completed replay recorded 6 music preparations, 24 voice preparations and 6 effect preparations. The shared mixer reported nonzero PCM and zero underrun frames for this replay. A separate windowed launch loaded slot 008. Its Windows audio session produced a nonzero signal in 23 of 45 samples, with a peak of 0.91. This measures output on the test machine; detailed comparisons of native fade timing and mix levels remain open. |
| Save and restore | Saving message 80 through the UI and loading it in a fresh process restored the outdoor background, character and track 7. Saving slot 008 at the action menu restored message 141 with the room, character and track 1. Another advance redisplayed the action menu and removed the character. Both later slots used the separate scoped CrySirror cursor. |

The replay used the standard `play` command on Windows with `--headless`, a 16 ms simulated tick, `CRYSIRROR_OFFSCREEN_PACING_MS=3` and a final frame capture. The OS audio check used the regular windowed player with audio enabled. To repeat the boundary check in that player, start a new game and hold Ctrl through the dialogue, or load the last pre-investigation checkpoint and advance after the text has appeared.

The release desktop build passed. Release tests passed for the Silky crate (7), the shared Eluna puppet library (15, with one external-motion fixture test ignored), and the block-compression decoder (3 targeted library tests). Running the same decoder filter across the image crate's integration test targets also tried to compile `tests/effects.rs`; two existing `ImageTransition` fixture initializers there lack `rule_table` and prevent that broader invocation from compiling. The release API reference generator produced the existing signature fingerprint.

The next gameplay checkpoint is choosing the action and inspecting a hotspot. Branch progression inside that interface and original-engine round-trips for the later slot format remain open.
