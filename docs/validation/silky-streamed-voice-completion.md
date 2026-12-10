# Silky streamed voice completion on Windows

The original message controller queries the voice channel and starts another one-shot while the repeat switch is active. The Ogg stream registers a DirectSound position notification at the decoded end of the circular buffer. The transfer that passes that position stops playback. A plain static one-shot and a query at the decoder's EOF both produced different results.

On the measured Windows shared endpoint the two cursors advanced in 10 ms transfers. The play position trailed the write position by three transfers. Eight independently generated source lengths at 22050, 32000, 44100 and 48000 Hz reproduced this relation in mono and stereo. Lengths exactly on a transfer boundary notified on the following transfer. The original game's 32189- and 164021-frame voices at 44100 Hz repeated every 760 and 3750 ms respectively. This is a desktop compatibility profile. Other original DirectSound drivers and the non-notification configuration have not been measured.

Silky uses the submitted channel's output-frame age and decoded frame count for this marker. Decoder preparation and source completion remain separate requirements. After source EOF, a requested repeat prepares a retained seek. A successful seek activates the next one-shot on the mixer clock. Disabling repeat during the silent gap cancels that start. Explicit stop and replacement release any pending seek. No delay is added to a mixer's generic source EOF query or to other engines.

The regression renders a synthetic tone in uneven host blocks, checks the actual PCM attack samples over multiple cycles and disables repeat between EOF and the next notification. The endpoint's cold-open delay and the time from software mixing to process loopback are measured separately.

## Story and recollection controls

A third-chapter message was replayed from an isolated original save. Pressing
repeat during its 10.266 s spoken line let the current take finish. The next
three onsets were 10.300 s apart in process loopback. The previous story
toolbar restarted the active line on the button press and looped at the decoded
length. Story, investigation and recollection now arm the retained one-shot
from the currently displayed message. Enabling repeat leaves its source cursor
in place.

A separate fast-forward trial compared the same spoken line before and after
the control change. With click-end disabled, the original finished the active
line and skipped new dialogue voices until manual advance resumed. With the
previous line already finished, the process output stayed quiet during skip.
The synthetic regression checks both click-end settings and the independent
music and effects channels.
