# First room investigation and the café checkpoint

On 2026-12-03 a Windows Release desktop player reached café message 84 from an empty CrySirror data directory. Its SHA-256 was `69a1e21212579df4a1ed9a178f52b3c81a1e2d56894cf034b360e9019a0b26a1`. All input used ordinary `play` and the title, investigation, save and load interfaces. The input track ran through the production WGPU offscreen host at 1280 × 720 with audio output disabled. The comparable original game observations used a separate window and private native slots.

```mermaid
flowchart TD
    N[New Game] --> A[01.MES action menu 144]
    A --> I[Initial CAREA map]
    I -->|Cancel| A
    I -->|Positive target| B[Later action menu]
    B --> T[Talk]
    T -->|Advance authored conversation| B
    B --> H[Later CAREA map]
    H -->|Cancel or investigate without satisfying gate| B
    H -->|Gate satisfied after fourth Talk and wall investigation| M[Move enabled]
    M -->|Choose Move| S[Room exit and scripted surface transitions]
    S --> C[01_02.MES café message 84]
```

| Observation | Result |
| --- | --- |
| Before selecting the second wall | New Game, first map wall, then four Talk selections. An ordinary slot recorded menu 144, actions 1,1,0,0 and bytes 100–106 equal to 0,0,0,0,4,0,1. |
| After the wall | The later map's wall event completed. The second slot recorded menu 144, actions 1,1,1,0 and bytes 0,0,1,0,4,1,1, matching the original manual slot 038. |
| Move | A new process loaded the second slot through title Load. Selecting Move reached message 433 and background BG009_00. Holding skip then crossed the authored transfer to 01_02.MES. |
| Café save and restore | Saved in the café via F6. Three new processes loaded that isolated slot through title Load. Zero, one and two Enter presses stopped at messages 84, 85 and 86, at the pending instruction PCs 17927, 18144 and 18538 respectively. Message 84 displayed BG012 and used music track 2. |
| PC comparison boundary | The line displayed by the original window maps to the label entry at 0x4598. The restored CrySirror PC 0x4607 is the pending text wait inside that label. The native window capture did not expose the native interpreter's live pending PC. |
| Next observed boundary in this executable | Continued skip reached the notebook unlock at message 183. It stopped explicitly at syscall 29, group 44, pending PC 0x9f60. Notebook playback requires the later implementation and a separate replay. |

The installed-MES tests also ran the three valid initial targets and three orders of the four later targets, including repeat visits, cancellation and the locked movement gate. A subsequent native-engine or host change requires a new candidate identity and replay. Private tracks, raw native saves, images and runtime reports are kept outside Git.
