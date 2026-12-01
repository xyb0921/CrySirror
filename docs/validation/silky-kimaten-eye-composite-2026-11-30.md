# Kimagure Temptation portrait eyes

## Comparison

The Windows release player launched the installed game via `kimaten_patch.exe`. Both the original game and the CrySirror Anne Viewer used the blue checked dress (`TA10_H0007.PSB`), the first expression, the 28% zoom setting and actions 001 and 002. Native and CrySirror captures were taken in independent runs. Blink phases were matched by the amount of visible iris. For open eyes, patches were aligned by translation separately for each eye after normalizing the supplied original screenshots to the 1280-wide client canvas.

## Rendering

The head-turn track contains a deformation for the entire eye. The Silky model starts a nested player for each eye, and again for its iris. Previously the inherited mesh was discarded at this boundary. Retain completed parent meshes with their coordinate frames and apply them from nearest to outermost after evaluating the child geometry. The draw mesh and mask consume the same vertices. A cropped iris uses its own pivot within the authored eye domain. The later anchor pass can translate the deformed grid and its bounds together.

The eye-shadow material uses mode `0x118`. The installed E-mote driver maps the masked mode `0x108` to a per-channel minimum mixed with the destination by source alpha, preserving destination alpha. Previously the adapter presented this texture as a normal source-over layer. Silky portraits now filter and composite in stored RGB values. The shared puppet frame carries this choice into the GPU path and CPU snapshots. Existing frames without this setting retain linear-light sampling and compositing. Destination reads for the darken operation use the clipped region occupied by the mesh.

The model inserts a type-zero interval between two authored images on the white-of-eye layer. The frame decoder retained the previous drawable throughout this interval. Removing the drawable during that interval withdraws both its color and its use as an eye mask. The terminal hold and the control state used for subsequent interpolation are preserved.

## Observations

* Two separate 710-frame Viewer replays reached the requested outfit, face and action. Compared with the supplied open-eye references, the mean absolute RGB byte difference on dark reference pixels decreased from 27.48 to 6.93 for action 001 and from 23.10 to 6.48 for action 002. Here dark means all three reference channels below 115. This measures the shadow and lash edges, not the accuracy of the whole pose.
* In both recorded blinks the old player drew a light strip on top of the closing eyelid. Both updated runs withdrew it at full closure, as in the original. When compared with separate original 1280×720 recordings, both eyes jointly aligned to within one pixel of translation in each selected open-face crop. This is the translation of the crop; it does not bound individual pixel differences.
* A private copy of manual slot 001 restored the corridor at message 82 with the first story costume. With standing animation disabled, the frames at 600 and 700 were identical. With it enabled, 138,000 pixels changed in the same interval.
* The Windows release puppet, bridge, shader and Silky suites passed 45 tests with one existing ignored test. The cropped nested mesh and anchor test, the drawable-interval regression and the two historical type-zero hold tests passed. The full codec suite reported 104 passes and the same two failing baseline tests as the clean base commit `83ddbe5a`: `timeline_hold_markers_do_not_pollute_authored_ranges` and `builds_single_cell_strip`. The clipped and masked darken test was also run explicitly on the RTX 4060 Laptop GPU (Vulkan) and passed. The generated API reference fingerprint check passed.

The package entry script also passed a 100-frame clean-state title launch. The Windows player SHA-256 was `cec20f4c77cd2cde9afea9565ed70a3051efd0038a87f1aad5bac4cb951679b2`.

The comparison uses the owner's installed title and private save copy. Original frames, game models and saves stay in local verification storage.
