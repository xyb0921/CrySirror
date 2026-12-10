# Kimaten R30.1 audio measurements

## Sound levels and speaker changes

The Windows reference player applies its master, channel and speaker sliders before mapping their product to DirectSound attenuation. The enabled range is −5000 through 0 hundredths of a decibel. A disabled control mutes the channel. The sound settings dispatcher reads the master and bus percentages, multiplies their normalized values by 5000, truncates to an integer and subtracts 5000. For speech it includes the selected speaker in the same product. Silky now supplies the corresponding PCM amplitude to the shared mixer.

The native 102-room immediate speech was recorded with the same output endpoint, source, master and speaker levels. Each row uses the median amplitude fit of 16 temporally aligned voiced windows, divided by the full-volume measurement. Two independent recordings at full volume produced amplitude fits of 1.40747 and 1.40752 relative to the stereo decoding reference. The normalization cancels the mono-to-stereo mixing convention.

| Voice slider | Recorded amplitude relative to full | Requested PCM amplitude |
| --- | ---: | ---: |
| 0% enabled | 0.00319 | 0.00316 |
| 25% | 0.01349 | 0.01334 |
| 50% | 0.05688 | 0.05623 |
| 75% | 0.23987 | 0.23714 |
| 100% | 1.00000 | 1.00000 |

The same recording with the voice switch disabled yielded no matched speech. Combining two 50% sliders produced a measured ratio of 0.01349 for both master with voice and voice with speaker. The parent revision used linear amplitude for sliders and treated an enabled zero slider as silence.

An immediate voice now submits the destination speaker's gain in its asynchronous play request. Previously an actor change could submit the preceding speaker's gain. A synthetic replacement test on the parent recorded gains of 0.9 and 0.9 when the first speaker was muted and the second enabled. Tests cover that transition, cancellation of the pending preparation, slider composition, mute and the separate effect lane.

Reference observations use the isolated Windows game process, 44.1 kHz stereo PCM and the same 48 kHz render endpoint. The source audio, per-process recordings, capture tools and saves are retained outside Git. These measurements establish amplitude behaviour. The playback completion and animation clock measurements have separate acceptance criteria.
