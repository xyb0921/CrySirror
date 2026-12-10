# Silky streamed voice completion on Windows

The original message controller queries the voice channel and starts another one-shot while the repeat switch is active. The Ogg stream registers a DirectSound position notification at the decoded end of the circular buffer. The transfer that passes that position stops playback. A plain static one-shot and a query at the decoder's EOF both produced different results.

On the measured Windows shared endpoint the two cursors advanced in 10 ms transfers. The play position trailed the write position by three transfers. Eight independently generated source lengths at 22050, 32000, 44100 and 48000 Hz reproduced this relation in mono and stereo. Lengths exactly on a transfer boundary notified on the following transfer. The original game's 32189- and 164021-frame voices at 44100 Hz repeated every 760 and 3750 ms respectively. This is a desktop compatibility profile. Other original DirectSound drivers and the non-notification configuration have not been measured.

Silky uses the submitted channel's output-frame age and decoded frame count for this marker. Decoder preparation and source completion remain separate requirements. After source EOF, a requested repeat prepares a retained seek. A successful seek activates the next one-shot on the mixer clock. Disabling repeat during the silent gap cancels that start. Explicit stop and replacement release any pending seek. No delay is added to a mixer's generic source EOF query or to other engines.

The regression renders a synthetic tone in uneven host blocks, checks the actual PCM attack samples over multiple cycles and disables repeat between EOF and the next notification. The endpoint's cold-open delay and the time from software mixing to process loopback are measured separately.
