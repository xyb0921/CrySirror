# KAG parser technical debt

## SATD-kag-native-return-policy

Native ExtKAGParser restore resolves a saved call line before publication. With
fuzzyReturn enabled it tries the ten following lines before the ten preceding
lines, as in ExtKAGParser 0.1.4.3. The ordinary in-memory call-frame return in
src/parser.rs keeps its strict cached byte offset. It does not relocate if the
cached scenario is replaced after the call is pushed. The alternate
returnErrorStorage path is still unsupported.

Close when live call frames can recover the original label-relative position and
UTF-16 column following a scenario change, and test error-storage behavior,
normal return, and the saved-frame path independently.

History

- 2026-11-28. Added the bounded relocation for native-save reconstruction and
  kept the mode on the live parser, outside the original save dictionary.
