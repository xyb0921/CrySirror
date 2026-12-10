# Silky automatic reading timing

The Windows message presenter computes an automatic reading deadline when a message is entered. The input length is measured in pairs of CP932 bytes across the displayed buffer. A line break counts as two bytes. At the middle auto-speed setting the deadline is 500 ms plus 125 ms per pair. The original tests the clock strictly after the deadline. The percentage is normalized in single precision before scaling by 250 in double precision and converting to the integer per-pair duration.

The opening, MES room messages and recollections share this timer. The text-reveal speed and its enable switch control how much text is visible. The native character interval is 150 ms scaled by the inverse text-speed fraction. The four native punctuation entries add 300 ms. At maximum text speed the message appears immediately. New voices still prepare asynchronously and the existing sound completion query is evaluated separately.

For a fourth-recollection Windows run at 50 percent, three consecutive unvoiced messages contained 26, 14 and 35 native units. Their expected deadlines were 3750, 2250 and 4875 ms. Successive window recordings placed the corresponding text resets 3781, 2267 and 4897 ms apart. The next independently identified voice began 60 ms after its page reset. These measurements include the present and capture cadence. Full recordings and game fixtures remain private.

The synthetic test covers double-byte characters, a line break, odd single-byte counts, both speed extremes and the strict deadline boundary. It also changes the text display settings while retaining the same automatic reading deadline.
