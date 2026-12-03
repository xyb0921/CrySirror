# Kimaten room investigation

## Profile and addresses

The R21 code baseline is `10d1962c`. Read the installed `01.MES`, `01_02.MES` and `LIBLARY.LIB` from the scoped script mount. The primary label entries are little-endian byte offsets from the end of both tables. Labels in these story modules identify the `0x19` instruction itself. Branch operands are big-endian offsets into the same code body. The two story modules have 492 and 761 labels respectively. The library has no labels. Its 52 registrations use an argument count, an identifier and a `0x16` registration whose operand skips the function body.

The reference executable for these observations has SHA-256 `5cd4c8839bf90546fa229c05e04d8b7c987c2691bcbdf454374ed7719e7bfa0f`. At preferred VA `0x4bd67c` its interpreter fetches an opcode and dispatches through the tables at `0x4bda34` and `0x4bd974`. `0x14` pops the predicate and seeks only on zero. `0x15` always seeks. `0x16` pops both registration values and seeks over the function. `0x17` pops an identifier, then as many arguments as the registration specifies. The last supplied argument occupies local index zero.

The multiplication handler at `0x4a7e90` pops two values and calls the integer multiply at `0x4a7982`. The following byte is a separate opcode. In the message flag expressions, `0x36 0x3d` multiplies and then ORs the integer result with the masked previous value. The OR helper is at `0x4a7a97`. The local store at `0x4aa6e0` likewise uses stack operands. The newline handler at `0x4aafc0` does fetch a byte from the stream. Two third-party catalogues describe different instruction widths. The implemented widths above follow the installed executable. [Silky catalogue](https://github.com/TesterTesterov/mesScriptAsseAndDisassembler/blob/e7301f1b9ff1be15084594b6b4fdbf7c0f72ba41/silky_mes.py) · [AI6WIN catalogue](https://github.com/TesterTesterov/AI6WINScriptTool/blob/ab32ab1937666d401e58a6c2da423dac80fa2b3d/ai6win_mes.py)

## Script and original-player observations

The library registration pass derives every function's arity, entry and end from the LIB file. Execution maintains a return stack and frame-local operands. A system call can suspend with its instruction PC and arguments intact until the host supplies its result. The interpreter bounds variable indices, strings, stack size, calls and instruction count.

Record service 27 uses the two low words of its key operands. Command 4 at native VA `0x4b9430` copies a range from the secondary tagged bank into the named record. Command 2 at `0x4b90f0` restores that range to a supplied starting slot, and returns 1 for a match or 0 for a missing record. Commands 5 and 6 remove one record or a whole key group. The alternate byte store `0x11` writes a separate bank at native object offset `0x30`. The normal byte bank is at `0x18`.

| Site in 01.MES | Evidence |
| --- | --- |
| Label 142, `0xa2ee` | End of the linear opening. Control reaches the action setup through labels 143 and 144. |
| Label 144, `0xa3c8` | System call 29, group 42. Action availability is populated from the byte flag bank, including 106 and 105. The script stores the result in value register 18, then branches on that register. |
| Label 145, `0xa4b4` | System call 29, group 41. The script supplies the initial CAREA member as an operand. |
| Label 160, `0xbea5` | The later room uses a different CAREA member. Each map contains one byte per logical pixel over 1280 × 720. The initial map contains values 0, 1, 2, 4 and 255. The later map also contains 3. |
| `0x2beaa` | A conjunction checks byte slots 104, 102 and 105 before entering an additional event. Labels 429–432 are inside that event. It sets flag 105 and loops back. |
| Label 433, `0x2c261` | Branch target for the next story path. Reaching this address through the normal player and establishing a later stable node require separate route evidence. |

On a private copy of the original player, New Game and the skip controls reached the single enabled investigation action. Clicking the empty second action left the menu open. Choosing the first action opened the room cursor, and the bottom-right return button restored the action menu. Re-entering and clicking the wall at logical coordinates approximately (384, 288) triggered the first investigation. The returned room displayed the bag and the second action was now available. Selecting that action returned to the same two-action menu after its dialogue.

Saving from this menu through its toolbar wrote a new record to a previously empty private slot. The main record grew from 4 to 106 bytes and recorded module `01.mes`, label 144 and the updated background. The 14,848-byte flag companion differs from the entry autosave, including the two bytes at offsets 1044 and 1046. These observations cover one save point. Full native slot import/export and other branches require additional evidence. Private slots, game data and captures stay outside the repository.
