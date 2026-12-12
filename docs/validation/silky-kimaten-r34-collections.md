# Kimaten R34 and collection navigation

On 2026-12-12 the user confirmed a completed Windows playthrough on R34-RC1
(`567ed2059a13067d47ea4d05ad56f34f5ddc80c9`). The separate engineering
record covers six endings, return to MAIN, persistent progress across 47
segments and 221 passing adapter tests. The Windows Release executable had
SHA-256 `eb0d1409200ca18b8ccdf45e413357487817e984313b0c107b99b4336924c7cd`.
The collection shortcuts were reported separately after that acceptance.

## Profile and reproduction

For the reviewed patched executable, CGMODE, SCMODE and SOUNDMODE contain
exactly the two other tabs from 0xa00 (CG), 0xa01 (Scene) and 0xa02 (Music).
The respective draw calls at preferred VAs 0x452d31, 0x46bd1c and 0x47af31
pass the same IDs. Scene uses 210 by 164 cells with the middle tab selected.
OMAKE.MES dispatches V19 values 0, 1, 2 at code offsets 0x7e0, 0x80d,
0x83a. Its calls to library 13 at 0x4ca, 0x5b7 and 0x9db select track 21
for CG, Scene and return to MAIN. Music is a preview screen without a
default selection.

With the earned cumulative state in ordinary desktop play, all four
outgoing clicks from CG and Scene remained on their starting screen in RC1.
The two Music exits reached the right menu but left its background music
stopped. The gallery's local selection only changes pages or images, while
Scene's old handler filtered everything except Back and unlocked entries.

## Contract

Resolve shortcuts only on the three top-level pages. Use the same collection
load as Bonus, retire the prior menu on transition, and wait for pending
storage before the next input. The Music exit saves changed volume before
stopping preview and switching. Direction keys retain logical focus until a
pointer move or click. Enter and Space activate focused tabs. This is a host
keyboard policy, without a claim of native key-repeat timing. Subviews,
modal confirmations and earned grants retain their own rules. No save format,
story or rendering algorithm changes.
