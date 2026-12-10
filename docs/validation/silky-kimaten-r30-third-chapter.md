# Kimaten third chapter

The R29 release and candidate tags both identify `3c413e1b0c15041329e97d0a93eebdebcc2efbbc`. The owner accepted the shared particle presentation. The two second-chapter routes and their cold restores were engineering checks. See [the R29 validation](silky-kimaten-r29-chapter-end.md).

## Scenario entry and return

The profile verifies the third-chapter room scripts against their individual digests. Regular play starts at `03.MES` label 1, PC `0x26d`. The script transfers to `03_02.MES` at `0xf75f`, then to `03_03.MES` at `0x16d4d`. Eight call sites in the latter module cover four rooms. The first and subsequent visits take different call sites. The map derives the remaining destinations from script state. In the studied routes the fifth door on the map is room 202 and the sixth, room 203, stays disabled.

Room 103 can enter `03_03_103.MES` through `03_03_B-3.MES:0x10c8c`. An original save from its label 25 after first visiting room 102 has two suspended return addresses, `0x8dd8` in the map and `0x10c8d` in the outer room. SK02 binds the active module and both callers by digest before resuming. The final room returns to the map script, which enters `03_04.MES` at `0xb7fe`. The three choices at label 34 take distinct authored paths. The chapter ends at label 775, PC `0x52374`. The next regular message is `04.MES` label 1, PC `0x233`.

## Native presentation and audio

Group 47 takes an atlas item and a mode. Paired calls place the second stack item on the left and the first on the right. A second index of −1 selects the centered layout. Each tile measures 410 by 410. There are three columns beginning at y=624 on the 1480 by 1500 evidence atlas. The production scene uses its stored-byte alpha blend. The native animation fades in for 12 updates, holds for 128 and fades out for 12. The original 103-room sequence advances with no confirm input. A measured second confirm left the timed display running. Holding skip ended it early. The timing and item-4 layout were observed in the original. The other paired layouts have routine and synthetic coverage.

Voice service 18/1 starts a clip on native voice lane zero immediately. Service 18/5 attaches a voice to a message. The adapter sends immediate playback through its existing voice channel, with speaker gain and an asset-scoped OGG path. Library service 16/7 queries the specified effect lane and yields a boolean from the audio host, including a pending preparation on that lane. A real-time run of room 201 reached library function 15 with the effect still playing. Its cancel poll at library PC `0x18bb` tests Escape, Delete or the secondary mouse button. The installed-script regression keeps the effect busy for a poll to exercise this path.

## Reproducing the checks

The synthetic service tests run with `cargo test --release --locked -p crysirror-silky --lib`. The installed chapter test also uses the pinned scripts, voice cue files and two legitimately earned SK02 saves supplied through `KIMATEN_SCENE_SCRIPTS`, `KIMATEN_ROOM_CUES`, `KIMATEN_R30_MAIN` and `KIMATEN_R30_ALT`. Run `installed_third_chapter_routes -- --ignored` with those paths. It replays actual menu choices, restores the investigation and nested waits, and asserts the final message and branch grants. A private run may instead supply a start cursor and JSON array of player inputs with `KIMATEN_R30_START` and `KIMATEN_R30_INPUT`. Optional captures go to `KIMATEN_R30_SLOTS`.

The nine third-chapter modules contain 16,597 static service sites, including 6,237 in the last module. Startup selectors 1/8 and 27/10 are behind the value-bank 55 bit 0x1000 guard. Inside that path bit 0x10000 distinguishes the two cases. The normal third-chapter traces did not execute either selector. Their host behavior remains unverified. Private scripts, saves, artwork, window captures and per-site traces are kept outside the repository.
