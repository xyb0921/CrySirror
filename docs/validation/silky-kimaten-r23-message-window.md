# Silky message-window models and the room event

The Kimaten profile uses the existing MES machine to advance from the notebook
through the two paths that rejoin at message 242 in `01_02.MES`. The tests
start with room interactions in `01.MES`. The ordinary desktop player can
also resume at a stable dialogue using a versioned room slot.

## Message window

At label 204, PC 0xb905, service 29 group 10 operation 6 binds two PSBs to
the message window. The first logical argument selects the low expression bank
and the second selects the high bank. The VM pops these in reverse order.
Native routine 0x441220 looks up the pair. Rebinding the same pair reuses the
players. A changed visible pair survives until the incoming presentation
finishes. The first presentation takes 16 update steps and a replacement
takes eight. Service 11 fades out, and 12 clears the players.

At 0x43f360 the expression index selects the bank. Each bank retains its last
expression and blush. The arm, main motion and queued idle are sent to both
players. The host advances the hidden bank without publishing it to the scene.
The window uses the existing portrait pivot, a 35 percent scale, and its own
placement. Group 40 still owns the full standing planes. Its move operation
adds the signed script offset to an existing plane.

Dialogue voice cues can switch motion on a standing plane after a timed
offset. A checkpoint records the elapsed offset and the next pending cue.
After a cold restore a completed cue remains consumed. The shared E-mote
runtime handles animation sampling, deformation and rendering.

## Cut-in and the branch

Service 19 stages the AKB named by the script on surface 2. Group 999 presents
and withdraws the cut-in over the existing room. The authored AKB rectangle
defines both the source UVs and the destination region. For the sword event
it is [0,151,1280,566) on a 1280 by 720 canvas. The native task translates
and fades this event layer across eight steps in either direction. Only the
base and authored cut-in region contribute to the composite.

The jump instruction at PC 0xeeaa evaluates scenario byte 101. Counts below
three take messages 237 through 241, including the cut-in at 238. Three
inspections reach 235 and 236. Both paths rejoin at 242. The ordinary
interpreter executes the condition, library and wait calls from the mounted
scripts. The decoder and machine have no dependencies on these message IDs
or on the model filenames.

## Evidence and limits

The private original comparison used separate native saves for the two
interaction histories. Their flag banks, saved resource lists and observed
messages support the branch and scene observations. Individual native
instruction timings were not captured. The test-only MES trace records the
CrySirror side, including executed opcode, module, PC and service arguments.
Install-dependent tests exercise both branches and checkpoint restoration.
Synthetic tests cover pair reuse, replacement, bank selection, retirement,
AKB bounds and diagnostics without including commercial resources.

SK02 persists semantic state and reconstructs model players and the cut-in
through the asset service. Earlier room slots supply defaults for the added
fields. These slots are CrySirror checkpoints. Native saves are independent
evidence. The later voice event in `KT_A0241.VO` (record type 2, label 382)
is outside the verified unit. Exact audio completion, animation phase and
other platform hosts have separate validation requirements.
