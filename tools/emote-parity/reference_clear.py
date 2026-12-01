"""Create a private ViewerMirror v0.4.4.3 capture-source copy with a selectable clear."""
import argparse
from pathlib import Path


def with_clear(source):
    signature = "private static byte[] CaptureViaCanvasTexture(Emote emote, int width, int height)"
    clear = 'D3DClearTarget, 0x00000000u, 1.0f, 0), "Clear(canvas)"'
    if source.count(signature) != 1 or source.count(clear) != 1:
        raise ValueError("expected the v0.4.4.3 canvas capture and its transparent clear")
    return source.replace(signature, signature + """
        {
            return CaptureViaCanvasTextureOver(emote, width, height, 0u);
        }

        private static byte[] CaptureViaCanvasTextureOver(Emote emote, int width, int height, uint clearArgb)"""
    ).replace(clear, clear.replace("0x00000000u", "clearArgb"))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("original", type=Path)
    parser.add_argument("new_copy", type=Path)
    args = parser.parse_args()
    updated = with_clear(args.original.read_text(encoding="utf-8-sig"))
    with args.new_copy.open("x", encoding="utf-8") as output:
        output.write(updated)
