# Kimagure Temptation opening on Windows

The patched Japanese executable was selected through installed-game detection. The original player ran from a private copy. The desktop test, the replay and the handoff build each used an independent player save root.

| Path | Observation |
| --- | --- |
| New Game | The shipped executable opened the four cards and apartment background, then rendered the original first narration. Original and CrySirror captures also showed the same speaker and dialogue at message 17. |
| Settings | Both the title button and the story gear opened the reading controls. A changed text speed persisted on return and across a fresh process. The progressive and read-skip switches responded. |
| Skip | With a 16 ms simulated tick, holding Ctrl for 53 frames advanced from message 0 to 7. Extending the replay after release left the message at 7. Held Ctrl also advanced unread text with read skip enabled. A Windows window test sent an actual held Control key and observed later narration. |
| Save and Load | The desktop Save button, first slot and confirmation wrote the slot. A replay saved message 7, advanced further, restarted the executable and loaded message 7 through the title. A separate replay used the story Load button. Cancelling an overwrite preserved the record bytes. A foreign slot remained untouched. |
| Native comparison | The original player wrote the same 103-byte SaveData layout for messages 0, 1, 11, 17 and 23. CrySirror read the original records for 17 and 23. A private original slot with its own FLAG, sel and thm files resumed message 7 after replacing only its SaveData member with the CrySirror output. This checks the scene cursor component. A new full slot consumable by the original engine remains unverified. |
| Boundary | Holding Ctrl through the 28 messages reached the explicit opening boundary. Later visual changes, investigation, routes and sound remain outside the verified scope. |

Release verification used `cargo test --release --offline -p crysirror-silky` and `cargo build --release --offline -p crysirror-desktop --bin crysirror`. The five targeted tests passed. Desktop and offscreen runs used the same executable with Vulkan. For asynchronous storage replays the offscreen player used `CRYSIRROR_OFFSCREEN_PACING_MS=3`.

Launch with `crysirror play "<installation>/kimaten_patch.exe" --data-dir "<isolated state>"`. The story toolbar has Save, Load, skip and settings. Reading menus also accept F6 for Save, F8 for Load and F2 for settings from the story. Escape or right-click returns from a menu. Only the first eight manual slots and the reviewed opening record are covered here.
