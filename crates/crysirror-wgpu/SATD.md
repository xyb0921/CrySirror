# Renderer technical debt

## SATD-wgpu-zoom-fade-console-shaders

The shared WGSL compositor supports centered zoom fades. PS Vita and Switch
use offline GXP and DKSH shader packages that lack this composite mode.
`src/composite.rs` reports the missing capability before issuing the draw.

Close after regenerating the two shader packages, comparing centered sampling,
blend and endpoints with the WGSL path, and validating the packaged effects
on both platforms.

History

- 2026-11-28. Added the shared ZoomFade effect for the WGSL renderer and
  recorded the remaining native shader work.
