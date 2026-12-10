# Silky cover and model-opacity timing

In chapter three, the room 201 script starts the two-part sound effect on its own channel, covers the screen in 128 steps, reveals it in 128 steps, and then polls the channel. Three normal-play captures of the original Windows game included the complete 2.917-second source. Luminance samples in repeated captures showed about 2.13 seconds per transition. With the R30 desktop player the first transition finished within about 0.7 seconds and both finished within about 1.5 seconds of the captured sound onset.

The adapter previously advanced one authored step per host update. The sequence now samples discrete 60 Hz steps from the active presentation clock. Repeated timestamps preserve the step, a long frame may consume several steps, and entering a different screen discards the wall-clock anchor. A restored transition starts with its saved step. Sound completion remains an independent query by the script. Each E-mote instance continues to consume its own presentation intervals.

The synthetic tests exercise 30, 60, 120 and 240 Hz host schedules, repeated samples, a long frame, restoration, skipping and the signed opacity curve. The captures identify visible changes on the original logical canvas. They do not expose a private SDK update counter.
