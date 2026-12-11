# Fourth-chapter apartment observations

The two earned chapter-four message-250 checkpoints lead through the word
effect to the six-door selector in `04_03.MES`. At label 1 the enabled
rooms are 103, 201 and 202. Room 103 enters `04_03_E-4.MES`, whose inner
selector can call a second room. The script and its caller stack determine
the return destination.

## Room 202

At message 138 of `04_03_B-4.MES`, a type-4 record in the page's voice cue
selects a different pair of expression banks at 8246 ms. The original
message-window callback compares the current pair before applying the pose
and expression. On a change it replaces a visible pair over eight callbacks.
Showing a previously absent pair takes sixteen. A page exit finishes pending
events and publishes their scripted records.

The original was played from an earned message 126 through message 138.
A separate cold load of message 138 advanced to 139. The page's quicksave
and the next page contain the script-owned record groups. The mid-page
replacement is a separate presentation event. The synthetic regression
checks both generations, the first incoming alpha of 31, a cold rebind
between callbacks, and retirement of the replaced players.

At label 205 the player initially sees two topics. After the first choice
the original updates the available rows. When a single row remains it
moves to the middle. The route continues through the resident choices at
335. A normal Windows original replay reached the outer selector at label
35 after these choices. The installed-script regression enters 202 both
directly and from 103, selects topics in different orders, round-trips
the stable saves, and checks that the returned selector enables 103 and 201.

## Room 201

The call at `04_03_A-4.MES:0x27c1` uses group 1002, operation 2, mode 0.
The original displays a full-canvas image over black using two successive
six-step passes through rule 20. The image has per-pixel alpha. At each
pixel the incoming pass limits the image alpha to the rule threshold.
The outgoing pass subtracts the threshold from the image alpha and clamps
the result at zero. A native-window recording from message 22 to 23
matched these operations at intermediate steps. On the sampled red ink
the mean absolute errors were below 0.5 on a 0–255 scale.

A separate script transition later on the same page uses opaque artwork
and rule 304. This full-canvas rule has 921,600 bytes and a three-digit
asset number. Its identifier must survive the surface task and asset lookup.

The Windows desktop player cold-loaded the earned message-22 cursor, ran
both transitions and reached message 23. A second replay captured every
rendered step of the short first transition. On the fixed red-ink sample
grid, the original and desktop incoming pass had mean absolute errors
of 0.43 and 0.24 at rule phase 204. The outgoing pass at phase 307 gave
0.15 and 0.08 respectively. Each figure compares the window with the
same independently decoded asset and byte rule.

## Chapter decision

Speaking repeatedly to the first resident in 103 can enable the third
action at label 64. Taking that action after the required visits transfers
to `04_04.MES`. A first-history run reached message 19 and, in the original
Windows game, selecting option 1 at label 36 eventually wrote flag 3105
and entered `05_BAD1.MES`. A second-history run went from the inner map
through 201, 202, and 103 to `04_05.MES`. The first-history script can
also reach that module via option 2 at label 36.

At message 19 in `04_04.MES`, group 1002 operation 3 takes a centered
copy of surface 2 over the existing moving background. The original
starts at 1.2 times normal size and opacity 128. The eight updates bring
the copy to normal size and opacity zero. A fixed client-area sample
from the original window resolved scales 1.200, 1.175, 1.150, 1.100,
1.075, 1.050 and 1.025. The held-out mean absolute error during those
frames was below 0.6 on the byte scale. The underlying black pulse
continues across the effect. The adapter uses the shared image quad
with centered UVs and releases the quad at the end of the wait.

The original normal route continued past message 750 in `04_05.MES`
and produced an ordinary save at message 20 in `05.MES`. The current
adapter reaches the stable message 140 in `04_05.MES`. Continuing
requires the distinct native CS0405 presentation at PC `0xd519`.
Message 148 additionally requests style 6 and group 1002 operation 4.
Message 174 requests mode 2 of operation 2. The implemented mode 0 in
room 201 does not cover that call. The native fifth-chapter save records
the normal exit independently of adapter support for these intervening
presentations.
