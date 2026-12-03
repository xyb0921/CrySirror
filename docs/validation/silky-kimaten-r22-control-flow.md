# First investigation MES contracts and original comparisons

The entry is the last projected opening line in `01.MES`. From there the adapter runs the installed scenario and library. The first post-investigation acceptance point is the café in `01_02.MES`, messages 84–86. The same interpreter continues through the initial notebook acquisition at 183–184. The local review selector accepts a saved room slot. Its state must pass the same detached validation as an ordinary Load.

## Interpreter and library operations

| Bytecode or service | Implemented semantics on this route |
| --- | --- |
| 00, 01, 16, 17 | End event, balanced return, LIB registration scan, arity-checked calls with a return PC and frame-local arguments. The installed LIB declares 52 functions. |
| 02–06, 0C–11 | Indexed reads and writes for the observed byte, word, value and frame-local banks; 11 writes the extended byte bank. Transfer retains globals and creates the destination execution context. |
| 0A, 0B, 1C, 32, 33 | Compact and ordinary Shift-JIS text, newline operand, immediate integer and bounded byte-string operands. |
| 14, 15, 19 | Branch on popped zero, unconditional branch and label publication. Targets must be decoded instruction boundaries. |
| 34–36, 3A, 3C–3E, 41–43 | Typed addition, integer subtraction and multiplication, logical conjunction, bitwise AND/OR and the observed comparisons. Equality and inequality also accept matching operand types. |
| 18 and service 27 | Suspend with a pending call and operands; return a host value where required. Commands 2/4/5/6 operate on the interpreter's tagged record slots. |
| Services 2, 22, 25, 26 | Input confirmation and release, message/voice buffer policy, reviewed configuration queries and timed waits. |
| Services 15, 16, 18, 19, 20, 21 | Music, effect lanes and voice, retained background surfaces and rule wipe, cover fade, validated module transfer. |
| Service 29, groups 10, 11, 12, 14, 40, 41, 42, 44, 1007 | Message presentation, named resources and staged backgrounds, standing planes and VO cue tracks, pixel-labelled investigation map, action chooser and batched notebook notices. See the adapter contract for exact argument forms. |

A dispatch may execute up to 65,536 instructions before yielding. Limits include 256 stack values, 32 call frames and 1,024 bytes per VM string. A bad instruction or unmatched call reports module, PC, operation and context. The room-reset path explicitly accepts dismissal of absent objects; active unreviewed controllers and later scenario transfers require further implementation.

## Control flow and evidence

See [the investigation control-flow graph and cold-restore trace](silky-kimaten-r22-room-route.md), [standing colour and WGPU regressions](silky-kimaten-r22-room-rendering.md) and [the native state and save layout](../../crates/crysirror-silky/ROOM_MES.md). The ordinary New Game route and the separately seeded entry points share the same player implementation.

| Check | Original evidence | CrySirror verification |
| --- | --- | --- |
| Blank input and cancel | Blank action leaves the first chooser open. Map return goes back to the chooser. | Installed hit maps and released input exercises; Ctrl and Auto leave action/map selection pending. |
| Positive first selection | Initial wall interaction adds the bag and Talk. | Three distinct positive map values branch through the installed scripts. |
| Independent revisits | Starting from original slot 037, clicked bag, bag, floor, then saved on the later map in isolated slot 034. Module `01.mes`, label 160, action flags 1,1,0,0 and bytes 100–106 equal to 0,2,0,1,1,0,1. | A second ordinary New Game route performs one Talk and the same three clicks, saves on the same map, and compares both banks to that native record. |
| Talk and wall gate | Four Talks alone still leave Move disabled. After the later wall, native slot 038 has byte flags 0,0,1,0,4,1,1. | Two ordinary slots before and after the wall confirm the gate. Unit tests exercise other orders, repeats, cancellation and multiple first selections. |
| Move and café | Original window continued through room departure to café 84. | Process restart via title Load, then Move. Another cold load restores café 84, and consecutive confirmations reach 85 and 86. |
| Notebook | Original window displayed six acquired subjects and locked rows. The second article advanced 10 source pixels per button click or wheel notch. | Six script flags, selected/read state, locked rows, scroll bounds, and persisted read flags. Cross-menu return preserves the caller's script state. |

The original window does not expose live interpreter PCs. Comparisons distinguish an observed native save label, a PC inferred from a displayed line, and CrySirror's pending instruction PC. The room sidecar is scoped CrySirror state. R19–R21 opening slots retain their existing reader. Other native slot families and complete native write-back remain unverified.

The independently constructed VM fixtures exercise both outcomes of a conditional branch, text and newline suspension, and a library call that reads its arguments in reverse push order, changes a local, writes its result to the second value bank, and returns with the caller's earlier operand intact. The 70-test Silky Release run included the installed-script and private model matrices with no ignored tests.

At the desktop interface, holding Ctrl on a blank CAREA pixel left the map pending. Auto was active on the first wall message and remained active when the next two-action menu waited for player input. A history test published café lines 84–86, observed three entries, jumped to 84 and subsequently advanced to 85 with two entries. The normal third-recall route also reached 206 with zero foreground player textures and zero RGB differences against the independently decoded image above the dialogue box.

## Remaining boundaries

The live original's log has three rows and additional favourite controls. The investigation uses CrySirror's existing message-history presentation, including line playback and state restoration. Notifications use the observed text, timer and acquisition flags; their complete entry/exit animation has not been compared frame by frame. Native output-device completion, exact transition pacing, recall six and the unresolved R21 raster differences retain their earlier evidence boundaries. Subsequent scenario transfers, expanded articles, and complete game progression require new original traces.
A diagnostic fast-forward beyond the agreed checkpoint reached `01_02.MES` label 204, pending PC `0xb905`. Service 29, group 10, operation 6 receives two PSB names. The player reports the call and its arguments and stops. Its composition and transition still need original behavior evidence.
