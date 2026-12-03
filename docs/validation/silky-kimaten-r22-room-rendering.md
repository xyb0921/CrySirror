# Kimaten room rendering comparisons, 2026-12-03

The desktop player used ordinary title Load on an isolated slot created through New Game and room investigation. With executable SHA-256 `57e6fe48312daa196a4d75cffff0b575f5d5a62a6c9c1f69bad37dfcc8067f14`, hovering the same wall as in the original reduced mean absolute R/G/B error on 303,729 low-gradient samples from 9.76/10.89/7.89 to 1.63/1.19/1.67. This measures the CAREA highlight, including its background.

## Fourth Talk

A separate desktop build (`e1f8e5dab88ff656976b184032b82e70119e04434ae9600cbd2528a3258f8511`) completed the four normal Talk selections. It observed bytes 100–106 equal to 0,0,1,0,4,0,1 after the wall click. That build stopped at LIB group 48/3, label 236, before the wall event had unlocked Move.

Fixed-clock D3D9 reference images were compared with whole-frame WGPU captures after publishing each opaque player colour. The two model banks used the same eight reference frames before and after source saturation. The following counts are pixels where at least one RGB channel differs by more than 16.

| Bank | Neutral 128 | 160, before → after | Mixed RGB, before → after | 192, before → after |
| --- | ---: | ---: | ---: | ---: |
| TB00_H0007 | 3 → 3 | 17,046 → 9 | 13,263 → 7 | 16,920 → 10 |
| TB01_H0007 | 3 → 3 | 16,839 → 9 | 12,966 → 7 | 16,095 → 10 |

The production WGPU example used for the corrected captures had SHA-256 `f056fc606cbbf2db0797139718807ccf61da271009422f9de032d90924e76d82`. Coverage disagreed on 16 pixels for TB00 and 32 for TB01 at all four colours. At one overlapping translucent pixel the native RGB was (196,150,136). Saturating the modulated source before multiplying by alpha predicted (196,151,136). Saturating after the draw predicted (255,161,168).

## Previously accepted standing cases

The same example replayed action 008, action 164, the 008 blink transition, uneven playback, SDK publication and the eye cycle against the retained R21 native references. Across 218 sampled states there were no action, weight or variable mismatches. The native RGB peaks for the six cases were 87, 6, 48, 181, 248 and 6, equal to the corresponding recorded R21 peaks.

Across 69 captured images compared directly with R21 there were zero changed alpha pixels. RGB changed by up to two byte levels. Over the union of visible pixels the summed absolute RGB error against the native driver fell from 20,792,343 to 20,669,042. The number of pixels above the 16-level threshold fell from 107,981 to 107,973. These six cases cover the changed colour path. Full R21 regression and room-window acceptance require separate results.

The production renderer then replayed all 72 dynamic models at nine fixed times against their original driver captures. Across 648 frames the state and coverage matched, with 22 pixels exceeding the RGB threshold of 16, the same count as R21. The largest per-channel difference was 117 in both runs. Across the 98 standing cases and 744 frames the action/variable state matched. Comparing full images against the retained R21 output gave identical alpha at every pixel and a maximum RGB channel difference of two. All 744 images contained at least one changed RGB byte. These comparisons ran without image alignment.

The Release CPU snapshot suite passed 4/4, including the optimised quad and triangle rasterisers. The real GPU canvas suite passed 22/22 on three consecutive single-threaded runs with ignored tests included. All used the same test executable (SHA-256 `37ae9e26a2d02afee59b32936369efe5e0f5ecbba3861dc1ff532849a1d61e95`). The new rule wipe test compares the stored mask byte against the native phase before compositing. The historical Windows fault 0xC0000005 did not recur in these runs.
