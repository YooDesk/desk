"""Cross-adapter reapplication must not duplicate Rust fields or methods."""
from pathlib import Path
import tempfile
import unittest
from patch_aom_nonreference import patch as reference_patch
from patch_aom_reference_metadata import patch as metadata_patch
from patch_aom_keyframe import patch as keyframe_patch


class PatchTests(unittest.TestCase):
    def test_reference_then_metadata_then_full_reapplication(self):
        with tempfile.TemporaryDirectory() as directory:
            tree = Path(directory)
            common = tree / 'libs/scrap/src/common'
            common.mkdir(parents=True)
            codec = common / 'codec.rs'
            codec.write_text('''pub trait EncoderApi {
    fn request_idr(&mut self) -> ResultType<bool> { Ok(false) }
}''', encoding='utf-8')
            aom = common / 'aom.rs'
            aom.write_text('''    yuvfmt: EncodeYuvFormat,
                    yuvfmt: Self::get_yuvfmt(config.width, config.height, i444),
    fn support_changing_quality(&self) -> bool {
        let mut frames = Vec::new();
        if frames.len() > 0 {
            Ok(Self::create_video_frame(frames))
        }
        let bpp = if self.i444 { 24 } else { 12 };
        call_aom!(aom_codec_encode(
            &mut self.ctx,
            0,             // Flags
        ));

        Ok(EncodeFrames {
            ctx: &mut self.ctx,
            iter: ptr::null(),
        })
    }

    #[inline]
pub struct EncodeFrames<'a> {
    ctx: &'a mut aom_codec_ctx_t,
    iter: aom_codec_iter_t,
}
                    let f = &(*pkt).data.frame;
''', encoding='utf-8')
            keyframe_patch(tree)
            reference_patch(tree)
            metadata_patch(tree)
            first = (codec.read_bytes(), aom.read_bytes())
            keyframe_patch(tree)
            reference_patch(tree)
            metadata_patch(tree)
            self.assertEqual(first, (codec.read_bytes(), aom.read_bytes()))
            self.assertEqual(aom.read_text().count('fn output_reference('), 1)
            self.assertEqual(aom.read_text().count('let mut refs = aom_svc_ref_frame_config_t'), 1)
            self.assertEqual(aom.read_text().count('output_references.push_back'), 1)


if __name__ == '__main__':
    unittest.main()
