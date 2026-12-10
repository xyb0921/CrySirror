# E-mote Difference output on a zero-time restart

On Windows, replaying a Difference timeline after its blend has completed a fade-out seeks the new transitions to zero. The first draw still uses the retired track's previous scalar output. A second update at the same timestamp preserves that output. The first positive-time update publishes the new transitions. The base variables, reported blend ratio and local timeline time can all agree while the drawn pose differs.

The reproducer starts the first action, switches to the second, lets the original action fade out and then returns to the first action with a zero-time update. Two independent third-chapter models reproduced the error. On a 1280 × 720 logical canvas, the previous player had respectively 310,728 and 58,422 pixels whose largest RGB error exceeded 16 on the return frame. The next 17 ms step agreed on both models. Controls included first visits, returning before the fade completed, repeated timestamps and omitting the zero-time update. The native comparison used matched inputs and the whole canvas at its original position.

The player retains the Difference output on blend-directed retirement. An inactive timeline contributes nothing. Replay initializes the new transitions as before and a positive step replaces the retired output. The retained values belong to the model instance and its authored tracks. The synthetic regression exercises first playback, retirement, two zero updates, positive progression, explicit stopping and the distinction between base and drawn values.

The private reference driver, game models, captures and comparison manifests remain outside the repository. Window presentation, device audio completion and source-clock phase have separate measurements.
