# Channel-zero music selection and gain

After both accepted label-250 messages the script calls library function 14
with locals 64 and 15. At library PC `0x15b0`, service 15/5 records the
member name on channel 0. The script records the selected track, then calls
15/4 with channel 0 and 64 at PC `0x1843`. The ordinary player must keep
the currently audible song separate from the staged member.

In the observed Windows original, selection copies the name and sets a
pending flag. Activation consumes that flag and starts the selected member,
including when it selects the current track again. With music enabled the
channel starts at -5000 hundredths of a decibel. It advances toward the
configured music gain by an integer increment. For master 100 and music
65 the target is -1750 and the increment is 50 per nominal 15 ms update.
The 65th update reaches the target. The VM returns while the audio worker
continues the transition. The adapter uses the existing music loop markers
and starts the stepped envelope with the mixer's publication of the voice.
Old room saves omit the staged name. Live mixer handles and pending output
commands are excluded from SK02.

In two original-window runs at minimum enabled volume, the initial page
was confirmed once. Matching six excerpts of the music against the process
loopback stream placed the source onset 40.74 and 40.64 seconds after the
input release. Both next quicksaves were at label 251. The intervening
white text cards belong to the scenario. With master 100 and music 65 the
source started after 40.79 seconds. The measured source-to-loopback gain
at 0.20, 0.50, 0.80 and 1.10 seconds into playback was 0.00671, 0.02016,
0.06264 and 0.13490. The first portion of the source contains silence.
These are observations on one Windows audio device.

In a matched comparison using the physical button-up as the time origin,
the original reached the music onset at 41.025 s. An intermediate desktop
player took 28.395 s. The nine preceding region wipes advanced once per
redraw. The script requests 192 updates for the first wipe, 128 for each of
the next eight, and a 2300 ms hold for each. Using the existing 60 Hz
presentation clock for the wipe, independently of the hold, produced
41.197 s in the same Windows player and save. No delay was added to music
selection or activation.

On that corrected run the source-to-loopback gains at 0.20 and 1.10 s
were 0.00678 and 0.13328. The original yielded 0.00675 and about 0.13490.
Six steady-state waveform excerpts at 1–3 s located the same onset to
within one sample group (four samples at 44.1 kHz). Additional excerpts
later in the desktop capture drifted by up to a few milliseconds.
The 172 ms difference in trigger time remains a measured single-run result.
