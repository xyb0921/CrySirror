# Silky ending routes and presentation checks (2026-12-12)

The installed Kimaten profile uses the existing adopt adapter. The profile checks
52 numbered story modules. Tracing transfers across 67 MES and LIB members
found six story exits with paired notebook bytes, a write to B3007 and a
transfer to MAIN. The last six notebook entries supply their order and titles.
The dashes in row 35 are part of the presentation. A label in the table is the
exit label, which can follow the last interactive message.

| Row | Title | Module | Label and MAIN transfer | Notebook bytes | Condition | Film |
| --- | --- | --- | --- | --- | --- | --- |
| 31 | 約束 | 06_TRUE | 433 / 0x25230 | 935, 1935 | Three answers, B800 >= 3, B807 <= 3 | ED01 |
| 32 | 解決 | 06_2 | 288 / 0x1a272 | 934, 1934 | Three answers, B800 <= 2 | ED00 |
| 33 | 終幕 | 05_03_5 | 292 / 0x17305 | 931, 1931 | Topics exhausted before three successes | ED00 |
| 34 | 後悔 | 05_BAD2 | 189 / 0x11931 | 933, 1933 | None of B206, B208 and B209 earned | ED00 |
| 35 | — | 05_BAD1 | 192 / 0xed6c | 932, 1932 | First choice at 04_04 label 36 with B807 = 4 | None |
| 36 | 空白 | 06_BAD3 | 55 / 0x26a0 | 928, 1928 | Three answers, B800 >= 3, B807 > 3 | ED00 |

## Control and persistence

The VM evaluates the original signed comparisons. The notebook, evidence
selection and voice variants use the script arguments and the live option set.
Each correct topic advances B236. The route across 06_1 depends on the
investigation history. Loading an earlier chapter restores local choices and
call frames while preserving earned progress. In particular, B3105 at 04_04
label 356 precedes B3106 at 05_BAD1 label 180. Neither flag proves a return to
MAIN. Group 12 operation 10 stages an image name. Operation 11 commits its
gallery entry even when the current surface stays visible. Explicit background
loads can also grant entries. The two opening entries derive from reading
history. In 05_01_103_A the recording and a repeated conversation give access
to a separate image that a shortest ending route can miss.

The movie service uses the VSD presentation timeline. The staff sequence has
its own elapsed clock, including a 13,033 ms lead-in and a 107,000 ms endpoint.
Film completion must return to the script. In particular, 06_BAD3 has three
more messages after ED00 and 06_TRUE publishes two more gallery images.
At the title handoff the player retires room effects, media and presentation
state, then accepts a fresh start. Tests exercise both the ordinary player and
isolated interpreter states. Only ordinary gameplay qualifies for persistence
checks. The desktop host folds keypad zero into digit zero. Escape, Delete and
secondary click are distinct staff cancellation inputs on this host.

## Presentation evidence

At 04_05 label 140, group 1001 style 5 draws three additive lights over the
BG005G canvas. Each has a separate random stream. An initial 200 steps precede
32-step drift and short holds. The fitted native rate over 58 samples was
60.109 Hz. A synthetic long-frame replay checks the same seeds with a different
host cadence. A load restarts transient light motion. Style 6 starts the three
24-step departures at staggered times, retaining their current positions and
posting the first effect on lane zero. The shared VFX sprite packer publishes
Puppet geometry to the scene. Preserve its order relative to the background.

The paired mask presentation at label 148 reveals two layers on black before
the destination appears. A native rolling interval leaves some rule bytes at
their previous coverage. Precomputed mask channels represent those partial
values. The last reveal update presents both images and commits the next
surface in the VM. The following update starts the decay. At label 174 a
render-only caption survives the central expansion and subsequent fade without
restarting speech or accepting input. Group 993 retains a copy of surface 2
for a repeating displacement. Style 8 chooses a first image, advances cyclically
and alternates six visible and six hidden steps. Rule 61 uses the original
black-cover threshold with speed adjustment.

Independent native and Vulkan captures use the same 1280 by 720 canvas. In an
intermediate Release run, the style 6 comparison over 16 samples had mean
absolute RGB error 0.6893 on a 255 scale. The spinning layer's corner error
fell from 27.31 to 0.39 after correcting layer order. Independent random seeds
can produce different paths. These measurements describe the sampled captures
only. Private scripts, captures, saves and executable identities stay outside
this repository.
