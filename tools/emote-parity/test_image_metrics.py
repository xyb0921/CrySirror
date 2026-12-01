import tempfile
import unittest
from pathlib import Path

from PIL import Image

from compare import image_metrics


class CoverageTests(unittest.TestCase):
    def test_partial_pixel_is_kept_when_player_drops_its_alpha(self):
        with tempfile.TemporaryDirectory() as tmp:
            ref, cs = Path(tmp) / "ref.png", Path(tmp) / "cs.png"
            image = Image.new("RGBA", (1280, 720))
            image.putpixel((15, 6), (45, 60, 75, 94))
            image.save(ref)
            image.putpixel((15, 6), (0, 0, 0, 0))
            image.save(cs)
            region = image_metrics(ref, cs, [10, 5, 18, 11])
            self.assertEqual(region["region_partial_alpha_pixels"], 1)
            self.assertEqual(region["region_partial_alpha_rgb_mae"], 60)
            self.assertEqual(region["region_rgb_max"], 75)
            self.assertEqual(region["region_pixels_over_16"], 1)
            self.assertIsNone(image_metrics(ref, cs, [0, 0, 8, 6])["region_partial_alpha_rgb_mae"])
