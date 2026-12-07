# Kimaten dialogue event clock and background surfaces

The installed profile registers dialogue tracks from the data archive with service 29, extension 1007, operation 0. The active mainline first uses a background event in `01_02.MES` at label 382, PC `0x1ec13`. Label 394 uses the same operation with a different deadline. The background transition belongs to the dialogue. It does not acknowledge the message wait.

## Binary layout and coverage

Each track begins with a little-endian i32 count. Each record begins with four i32 fields giving its type, initial enabled flag, next index (−1 terminates the chain) and time in milliseconds from the start of the message. Offsets below exclude this 16-byte header.

| Type | Native payload | Installed count | Reviewed behavior |
| --- | --- | ---: | --- |
| 0 / 1 | Native reader spans 0x30c / 0x314 bytes | 0 | Explicit unsupported-type diagnostic |
| 2 | Two i32 parameters, 260-byte terminated member name, then 265 bytes per child | 10 | All ten use strength 100 and zero children. The nine distinct AKBs have a full 1280 × 720 coded rectangle. |
| 3 | Nine i32 values and one 260-byte field per positive bank entry | 114 | Scene portrait on its selected plane. One short-layout member and one plane-transition form are outside the implemented profile. |
| 4 | Same physical layout as type 3 | 18 | Independent message portrait, including its own pose and expression. |

There are 125 members and 142 records. 110 tracks contain one record, 13 contain two and two contain three. Installed MES and LIB operands reference 124 member names. The unreferenced short `KT_A0022.VO` has seven payload words ahead of its two names. The reviewed executable expects nine. `KT_A0067.VO` is referenced in a separate investigation branch and requests a type 3 transition with bank count −1 and transition 4. Both produce an explicit diagnostic. The ten background records parse, including a track with a separately enabled portrait record. Structural support alone does not establish behavior at every recorded call site.

## Original observations

The installed executable's preferred image addresses below identify the routines. Live observation used its relocated module base and an isolated copy of the original save directory.

* Record loader `0x465fc0` branches by type. Message entry `0x4663a0` establishes an OS millisecond timer. The scheduler `0x466680` scans enabled records in file order. A newly enabled later record is eligible in the same scan. Linked deadlines remain relative to the message origin.
* Type 2 preparation at `0x467990` binds the incoming image on surface 6. The update at `0x467bc0` increases opacity by 22 on each due update, clamps at 255, publishes the image to surface 0 and retires the overlay. A long gap makes the first passing callback eligible for one increment. The final record writer at `0x467f70` replaces groups 3 and 4 with the case-preserved background name at group 3, slot 0. A terminal event's record is written when leaving the message. Early acknowledgement follows enabled links and completes their effects.
* At labels 382 and 394 the observed source deadlines were 3,150 and 2,031 ms. The original changed from 0 to 22 and reached 255 over twelve updates. Both members reference `HG010100_00.akb`. In this installation the corresponding speech streams last approximately 4.694 and 4.531 seconds. The fade starts during speech. Its clock has no dependency on a host audio playhead.
* Opening a reading panel leaves the original live event controller attached to the waiting message. In the isolated original, the settings and notebook windows were open across the Type 2 deadline and its opacity reached 255. CrySirror continues the underlying clock when the investigation owns the panel. Only the visible story publishes scene changes. A disk restore still starts a new host clock anchor.
* SK02 stores the member digest, elapsed time, completed records and any partial opacity. Restore reopens the scoped original member and validates the cursor against its links, time and event type. A fresh process establishes a new host timestamp before advancing a saved transition. Existing SK02 records omit the optional opacity map.
* Reproduction uses the public synthetic tests under `room/voice/tests.rs`. The opt-in installed tests additionally accept `KIMATEN_SCENE_SCRIPTS`, `KIMATEN_ROOM_CUES`, `KIMATEN_MAIN242` and `KIMATEN_ALT242`. The last two are SK02 files at the two legitimate R23 investigation exits. `KIMATEN_VO_TRACE` can point to a private output directory for per-message observations.

## Mainline boundary

The two saved histories retain investigation counter 0 and 3. On the installed route the static CG sequence returns to the investigation room at label 448. The dialogue at 450 is a loadable message. Acknowledging it dispatches service 29, group 48, operation 0 at `01_02.MES:0x22c85` with `hg010200_0`. The existing recollection path owns a separate segment player. Mainline integration needs live VM command dispatch, asynchronous model publication, story-layer ownership and cold restoration of the model and its command state. The current interpreter reports the call and its operands. The remaining module contains further such calls ahead of its authored transfer to `02.MES` at label 760.
