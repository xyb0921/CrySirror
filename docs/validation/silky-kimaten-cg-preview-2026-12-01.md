# Kimaten CG gallery

## Native evidence

The Japanese DL patch executable verified by the Silky profile has 32 gallery groups. Its group table at preferred RVA `0x169dc0` contains a starting variant ID, count and pointer to a difference-thumbnail sheet. The variant table at `0x169fd0` contains 261 numbered records in display order. Every full-view asset referenced by this revision is a 1280 × 720 AKB. CGMode uses three overview sheets. Each contains four columns of 228 × 128 thumbnails; the game draws each thumbnail inside a 234 × 134 frame. CGView centers up to twelve differences at a time. Its largest group spans four pages.

The native renderer tests one low-bit-first flag per variant. The 14,848-byte `flagini.mes` system record stores those bytes at file offset `0x1090`. In the local installation the ordinary global file had bits 0 and 1 set. The separate completed global file had all 261 bits set. The title, three overview pages and the first two-variant selection sheet were captured from an independent native installation with a copy of the completed global file.

## Implementation

The adapter reads both tables as PE data from the verified executable. It uses the ARC asset mounted for each record and the native CGMODE.AREA screen rectangles. A partially seen group uses the first available difference thumbnail if its representative image is locked. Full view advances in catalogue order through unlocked variants and returns to the current sheet at the end. Gallery release is confirmed before the scoped save worker atomically writes its override. Original FLAG files are only read.

## Windows release verification

The release desktop executable built successfully. The Silky crate's release tests reported 15 passes and one ignored local standing-model matrix. A headless GPU input replay opened the gallery through the regular title menu, traversed all 261 variants in order and reached the final image. Four full-screen samples (IDs 0, 1, 259 and 260) matched independent decodes of the installed AKBs at every RGB pixel. Samples from all 32 overview tiles matched the corresponding atlas regions. Comparison to native window captures also confirmed the three page layouts and the centered first difference sheet; native window captures and independent decodes were measured separately.

Additional runs covered an empty save, a group with only its second variant unlocked, a malformed global file, four-page difference selection, cancellation and persistence of release, back navigation, and returning to the title. The delivered batch launcher opened the first full image using an independent copy of the ordinary two-variant global file. Its contents matched the source file after launch. These checks cover still CG browsing. Scene replay, music mode and interactive story events require their own validation.

## Completion indicator

With the ordinary two-variant FLAG000, the original gallery displayed 1% and the previous release displayed 0%. The native progress routine at RVA `0x83f80` clamps partial completion to at least one percent after truncation. Its draw routine at RVA `0x84290` uses 43 × 48 atlas cells on a shared baseline for the digits and the percent sign. The Silky adapter now follows both rules.

Desktop release input replays reached the index with 0 of 261, 2 of 261 and 261 of 261 unlocked. The displayed values were 0%, 1% and 100%. In each capture every opaque pixel of the expected number and percent glyphs matched the corresponding decoded atlas cells. An independent run with the two-variant save opened the first full image and returned to its variant sheet. The full-save replay advanced through all 261 differences and matched the previous verified final frame pixel for pixel. The Silky release suite passed 16 tests with one opt-in standing portrait matrix skipped.

## Multi-page difference preview

The original four-page sheet uses separate large-digit, slash and small-digit cells from CGMODE_P. The native draw calls at RVA `0x5560d` through `0x55791` place their units at (626,667), (639,673) and (666,679) on the 1280 × 720 screen. The arrows draw at y=663 and their input rectangles start at y=671. The previous desktop build rendered the fraction as one text label.

With a copy of the complete global save, desktop input replays opened group 8 (zero-based) through the bonus menu and visited all four pages. On page three the previous build differed from the decoded atlas at 286 of 289 opaque glyph pixels. The corrected build matched all 1,157 opaque glyph samples across the four pages. Comparing the same 58 × 35 region on page three to an original game window capture reduced mean absolute RGB error on the 0–255 scale from 25.38 to 6.37. This region includes the backdrop and translucent edges.

Input replays also returned from the last full-size image to page four, went back to the index and paged backwards. The footer regression test covers cell selection, placement and the single-page layout. The Silky release test suite passed 17 tests with its opt-in standing-model matrix skipped.

The packaged Windows player repeated the four-page checks and a 261-variant traversal. All three overview frames matched R2 pixel for pixel, and the final full image matched the earlier independently verified frame. The delivered batch launcher also returned to page four with its copied save.

## Keyboard selection and full-view navigation

In a separate run of the original DL game, moving Right, Down, Up and Left from the first overview cell moved the cursor through CG01, CG05, CG01 and CG00 on page one. Enter opened the first difference sheet. With the cursor outside its cells, two Right presses selected the first and second cells at logical coordinates (522,358) and (761,358). After returning twice with Esc, the original index showed CG06 under that cursor. In full view, Right and Left switched between the first two images. Moving left from the first image returned to its difference sheet.

R3 replayed the same Right key as a page turn and ignored Enter on the thumbnail. R4 maintains a focus position in logical game coordinates until the physical pointer moves or clicks. It follows the four-column selection rules, activates the selected control on Enter, and searches the unlock flags in either direction in full view. The index caption now numbers the first group CG00.

Twelve release-player input replays covered keyboard selection, returning to the index, mouse takeover, wheel paging, crossing a group boundary and moving before the first image. They also reached page four of the longest difference sheet and the last of 261 full images. The packaged launcher opened the second difference using the keyboard. The two first-group full images matched the independent AKB decodes pixel for pixel. The Silky release suite passed 18 tests. The opt-in portrait matrix was skipped for this gallery run. These comparisons certify navigation and the sampled full images; the default caption font and its appearance through the difference-sheet footer still differ from the native captures.

## Overview caption and difference-sheet composition

The native CG01 caption has white faces and a black outline. Its first four
Latin cells advance by eight pixels and its Japanese cells by sixteen. The
adapter now places the caption on the shared outlined glyph run. It uses the
project's available default face. The original caption and its INFORMATION
bar remain visible through the difference sheet's blue footer.

The sheet now blends its black upper region and black-backed atlas footer
over the index in encoded RGB with weight 203. The former opaque footer hid
the selection underneath it. The footer snapshot is restricted to 1280 × 65.
Navigation arrows, page numbers and the return button are painted afterwards.

The CG01 comparison used the same 1280 × 720 coordinates on the original
window and desktop player. In the caption rectangle (782,696)–(915,718),
mean absolute RGB error dropped from 45.15 to 29.31. On the first difference
sheet the same rectangle dropped from 10.17 to 6.74. The remaining caption
glyph shapes and antialiasing differ. A retained-layer test covers the mixed
cell widths, outline, encoded blend and single-pass footer opacity.

The packaged R5 launcher opened the second full image from its shipped test
state. Twelve input replays exercised navigation through the last of 261
images. The first two full images matched independent AKB decodes pixel for
pixel. All 19 default Silky release tests passed on this build.

## Mouse wheel and cropped 24-bit images

In the original full-image view, one wheel notch down moved from the first
CG00 difference to the second. One notch up restored the first image. With
two differences unlocked, scrolling past either end returned to the selection
sheet. With the complete save, scrolling forward from the second difference
opened CG01 and scrolling back restored the second CG00 image. Earlier CS
builds handled scroll input in the sheets but discarded it in full view.
The full-image branch now routes it through the same unlock-aware traversal
as Left and Right. Simultaneous forward inputs take a single step.

CG01 also exposed an independent decode defect. Its 1280 × 720 AKB stores
only rows 151 through 565. A 24-bit background stores BGR. CS interpreted
the following byte as alpha, so the title showed through in the surrounding
rows. The shared image decoder now emits opaque BGR padding regardless of
the unused byte. The native gallery window and an independent AKB decode
both show black there. The R5 full-screen capture differed from that decode
at 386,779 RGB pixels. Two other cropped assets, catalogue IDs 187 and 228,
already matched on R5. All three were also opened in the original game.

The synthetic codec regression includes a coloured background with a zero
padding byte, both 24-bit flag combinations, and an empty coded rectangle.
The input regression covers one step per input, sparse unlocks, both ends
and crossing into another group. Release results were 47 passes in the
image suite and 20 in Silky. Three external codec fixture tests and five
opt-in portrait tests were excluded from these counts.

The final packaged launcher ran the full gallery through the installed entry,
using a local copy of the unlocked test state. A replay advanced by one
wheel notch per image and captured each of the 261 full images at 1280 × 720.
Every RGB digest matched the corresponding independently decoded AKB, including
CG01. Seven separate wheel replays covered partial progress, a missing first
image, reverse traversal and group boundaries. The twelve existing navigation
replays passed again, including all four pages of the largest difference sheet.
Original-window comparisons cover sampled interactions and the three cropped
images. The exhaustive pixel comparison uses the independent decoder.

## Overview focus feedback

With the original gallery open, pointing at either arrow, each page tab,
return, release, scene or music changed the INFORMATION caption. The arrows
still gave their hint at a page boundary. The three page-tab hints used
the numbers 0, 1 and 2. Scene and music also switched to larger button art.
R6 left the caption empty on all nine controls and retained the idle art.

The adapter now reads the eight CP932 strings referenced by the verified
executable's CGMode caption routine. It selects the caption with the same
logical focus as the thumbnail grid. The two side buttons select the
second 164-pixel row of their existing atlas columns on focus.

The R7 packaged launcher replayed 17 focus and page states. Keyboard and
pointer selection produced identical scene-button captions. With a separate
two-image save, moving from an unlocked group to a locked one cleared the
caption. In the original-window comparison on the same logical canvas, mean
absolute RGB error across the scene button fell from 22.65 to 2.97, and
across the music button from 23.56 to 3.11. All nine caption regions moved
closer to the original. Glyph outlines and antialiasing still differ.

All 261 full-view RGB digests matched the independent AKB decodes again.
Seven scroll and boundary replays passed. The Silky release suite reported
21 passed and five opt-in portrait tests skipped. Focus checks cover the
gallery controls; playback in the separate scene and music modes is outside
this comparison.

The R12 portrait build was also replayed through the packaged launcher with
a private, fully unlocked save. Starting at the title, the replay entered
the CG gallery and advanced through all 261 images. Every 1280 × 720 RGB
frame matched its independently decoded AKB image byte for byte. The final
gallery state was page 3, group 31, image 260 (zero-based). The same release
passed the 17 focus and page states and the three caption checks with a
separate partially unlocked save.
