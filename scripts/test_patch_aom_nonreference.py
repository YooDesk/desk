"""Pinned adapter safety: a repeated build must not duplicate Rust methods."""
from pathlib import Path
import tempfile
import unittest
from patch_aom_nonreference import patch


class PatchTests(unittest.TestCase):
    def test_fresh_patch_and_reapplication_have_identical_bytes(self):
        with tempfile.TemporaryDirectory() as directory:
            tree = Path(directory)
            common = tree / 'libs/scrap/src/common'
            common.mkdir(parents=True)
            codec = common / 'codec.rs'
            codec.write_text('    fn request_idr(&mut self) -> ResultType<bool> { Ok(false) }', encoding='utf-8')
            aom = common / 'aom.rs'
            aom.write_text('''    force_next_keyframe: bool,
                    force_next_keyframe: false,
    fn support_changing_quality(&self) -> bool {
        let flags: aom_enc_frame_flags_t = if self.force_next_keyframe { AOM_EFLAG_FORCE_KF as _ } else { 0 };
        self.force_next_keyframe = false;
''', encoding='utf-8')
            patch(tree)
            first = (codec.read_bytes(), aom.read_bytes())
            patch(tree)
            self.assertEqual(first, (codec.read_bytes(), aom.read_bytes()))
            self.assertEqual(aom.read_text().count('fn configure_non_reference('), 1)
            self.assertEqual(aom.read_text().count('fn request_non_reference('), 1)
            self.assertEqual(aom.read_text().count('AV1E_SET_SVC_REF_FRAME_CONFIG'), 1)


if __name__ == '__main__':
    unittest.main()
