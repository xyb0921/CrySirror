# Kimaten fourth-chapter opening and room investigation

The user accepted the R31 Windows player at commit
`f06e31e4380c769a812706e00057de0fea863110`. The annotated `kimaten-r31`
tag and the RC1 tag on the personal fork both resolve to this commit. The
release receipt identifies the source tree as `fa074eaf841f1b5248cc76468ca14aefcd6a50a4`
and the player SHA-256 as
`b53d2688c3061e40abed4c2518bb434f1036cce407afabb29f4e12330a44969a`.
Ten launch entries and their isolated progress belong to this acceptance set.

The supported route begins at the earned fourth-chapter message in `04.MES` (label 1, PC `0x233`). A normal transfer at `0x137ac` loads `04_02.MES`. The installed profile pins its exact bytes. The action menu at label 2 and the four-region `BG009_A.CAREA` at label 3 use the existing VM input and save contracts. Examining the same region again, talking and leaving are ordinary script decisions. On leaving, the script compares byte 807 with 3 to select the later background and dialogue. The last stable page covered here is label 177, message PC `0x13d8f`.

Run the installed `installed_fourth_chapter_` tests with `KIMATEN_SCENE_SCRIPTS`, `KIMATEN_ROOM_CUES` and `KIMATEN_R31_CHECKPOINTS`. The last directory holds four locally earned chapter-opening SK02 checkpoints named `full-0.cursor`, `full-3.cursor`, `cross-0.cursor` and `cross-3.cursor`. Each route rebinds and round-trips every stable wait, including repeated visits to individual hotspots. It checks the starting and ending investigation count, recall flags, selected background and empty scenario call stack. A separate synthetic test checks the unsupported presentation diagnostic without game data.

## Original presentation at the boundary

After the player confirms label 177, PC `0x13dfa` calls service 29, group 1001, start style 2. Label 185 calls style 3 at `0x144cc`. The original dispatches both to its `CS0402` class. Its initial setup allocates three 1280 by 720 surfaces and a presentation sequence. One surface pulses black. In style 3 two additional surfaces sample native surface 2 in scanlines with horizontal phase offsets and clipped row copies. The original also admits style 3 as a fresh start. Release occurs at label 245. The rising-sprite implementation used in chapter two covers styles 0, 1 and 4.

Normal-speed original-window captures cover both activations and an input-free hold on label 186. Frame samples preserve the full logical canvas and host timestamps. They show continued changes while the page is held. These samples do not expose the original engine's per-draw clock or all intermediate surfaces. The adapter reports the module, label, PC, style, operand stack and state when it reaches this boundary.

## Later native controls

In a separate original-window traversal, the initial `04_03.MES` map enabled 103, 201 and 202. Entering 103 reached `04_03_E-4.MES`. A subsequent 201 visit from its inner map entered `04_03_A-4.MES`. A separate 202 visit reached the two-topic choice in `04_03_B-4.MES`. The menu saves retain the native caller and return address. Room 203 was locked at the observed maps. The old byte-815 discrepancy remains open. These observations describe original controls beyond the player's current presentation boundary. The later apartment modules, both chapter exits and the fifth-chapter entry require separate playback validation.
