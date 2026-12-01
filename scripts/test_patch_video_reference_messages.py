from pathlib import Path
import tempfile
import unittest
from patch_video_reference_messages import patch


SOURCE = '''fn run() {
    let (mut encoder, encoder_cfg, codec_format, use_i444, recorder) = match setup_encoder() {};
    #[cfg(feature = "vram")]
    c.set_output_texture(encoder.input_texture());
}
fn handle_one_frame(
    encoder: &mut Encoder,
) -> ResultType<static_refresh::FrameEncodeResult> {
            send_conn_ids = sp.send_video_frame(msg);
}
'''
STATIC_SOURCE = '''fn try_encode(
        encoder: &mut Encoder,
) {
    let drain_texture = !encoder.latency_free();
    let result = encoder.encode_to_message(frame, ms);
    if encoder.is_hardware() { encoder.disable(); }
    let send_conn_ids = self.sp.send_video_frame(msg);
}
use scrap::codec::{Encoder, EncoderCfg, BR_BALANCED, BR_BEST, BR_SPEED};
use scrap::codec::{EncoderApi, EncoderCfg, BR_BALANCED};
'''


class PatchTests(unittest.TestCase):
    def test_shared_wrapper_reapplication_is_byte_and_mtime_stable(self):
        with tempfile.TemporaryDirectory() as directory:
            tree = Path(directory)
            service = tree / 'src/server/video_service.rs'
            service.parent.mkdir(parents=True)
            service.write_text(SOURCE, encoding='utf-8')
            static=service.parent/'video_service/static_refresh.rs'
            static.parent.mkdir()
            static.write_text(STATIC_SOURCE,encoding='utf-8')
            patch(tree)
            first = service.read_bytes()
            stamp = service.stat().st_mtime_ns
            static_bytes=static.read_bytes();static_stamp=static.stat().st_mtime_ns
            patch(tree)
            self.assertEqual(first, service.read_bytes())
            self.assertEqual(stamp, service.stat().st_mtime_ns)
            self.assertEqual(static_bytes,static.read_bytes())
            self.assertEqual(static_stamp,static.stat().st_mtime_ns)
            self.assertIn('encoder.encode_input(frame, ms)',static_bytes.decode('utf-8'))
            text = first.decode('utf-8')
            self.assertEqual(text.count('let mut encoder = YoodeskReferenceEncoder::new'), 1)
            self.assertIn('sp.is_option_true(YOODESK_REFERENCE_CONTROL_OPTION)', text)
            self.assertIn('encoder: &mut YoodeskReferenceEncoder', text)
            self.assertEqual(text.count('pub mod yoodesk_reference_schedule'), 1)

    def test_unknown_common_input_signature_does_not_commit_service_edit(self):
        with tempfile.TemporaryDirectory() as directory:
            tree = Path(directory)
            service = tree / 'src/server/video_service.rs'
            service.parent.mkdir(parents=True)
            source = SOURCE.replace('encoder: &mut Encoder,', 'encoder: Unknown,')
            service.write_text(source, encoding='utf-8')
            before = service.read_bytes()
            with self.assertRaisesRegex(RuntimeError, 'common input'):
                patch(tree)
            self.assertEqual(before, service.read_bytes())

    def test_unknown_static_input_signature_does_not_commit_main_service(self):
        with tempfile.TemporaryDirectory() as directory:
            tree=Path(directory);service=tree/'src/server/video_service.rs'
            service.parent.mkdir(parents=True);service.write_text(SOURCE,encoding='utf-8')
            static=service.parent/'video_service/static_refresh.rs';static.parent.mkdir()
            static.write_text(STATIC_SOURCE.replace('encoder: &mut Encoder,','encoder: Unknown,'),encoding='utf-8')
            before=service.read_bytes()
            with self.assertRaisesRegex(RuntimeError,'static refinement'):
                patch(tree)
            self.assertEqual(before,service.read_bytes())


if __name__ == '__main__':
    unittest.main()
