# Kimagure Temptation first-visit title on Windows

Tested the local Silky adapter on the Windows desktop player built in release mode from the PR 3 base `83ddbe5a` plus the title changes. The game installation supplied all executable metadata, archives, scripts and images. The test used a separate player data directory. The native reference ran in a private installation copy with copies of the installation's save files.

| Check | Observed |
| --- | --- |
| Installed-game detection | Selecting the patched executable and selecting the directory both chose the same Silky profile. Explicitly selecting the original executable reported an unrecognized engine. |
| Resource mounting | The player mounted Script.arc, layer.arc and data.arc and opened the referenced MES, library, AREA and AKB members. |
| Desktop | The desktop window presented a 1280×720 title with the logo, character and six buttons. A separate capture of the original Windows player showed the same composition and two disabled buttons. |
| Pointer replay | In seven offscreen runs, hover and down changed pixels only in the first button. Release produced a scope notice, dismiss restored the original title, and the disabled button left the image unchanged. |
| Idle expression | After a five-second hold, the changed pixels stayed within the expression rectangle. The settled 447×341 RGB patch matched the selected original atlas cell pixel for pixel against an independent AKB decode. |
| Targeted tests | Release tests passed for MES operand and label bounds, AREA IDs and atlas bounds, staggered entry and idle expression transitions. |

Reproduce with `cargo test --release -p crysirror-silky`, `cargo build --release -p crysirror-desktop --bin crysirror`, then `crysirror play "<installation>/kimaten_patch.exe" --data-dir "<isolated state>"`. The window and offscreen cases use the same adapter. No narrative, native-save, audio or other-game regression verdict follows from these checks.
