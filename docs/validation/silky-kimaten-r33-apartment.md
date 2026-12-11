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
