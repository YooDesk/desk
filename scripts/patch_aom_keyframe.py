"""Expose libaom's next-input keyframe flag through the common encoder API."""
from pathlib import Path


def patch(tree: Path) -> None:
    path = tree / 'libs/scrap/src/common/aom.rs'
    original = path.read_text(encoding='utf-8')
    text = original

    def once(old, new, marker=None):
        nonlocal text
        if marker is not None and marker in text:
            if text.count(marker) != 1:
                raise RuntimeError('Duplicate AOM keyframe adapter marker')
            return
        if new in text:
            return
        if text.count(old) != 1:
            raise RuntimeError('Review pinned AOM keyframe adapter')
        text = text.replace(old, new, 1)

    once('    yuvfmt: EncodeYuvFormat,',
         '    yuvfmt: EncodeYuvFormat,\n    force_next_keyframe: bool,')
    once('                    yuvfmt: Self::get_yuvfmt(config.width, config.height, i444),',
         '                    yuvfmt: Self::get_yuvfmt(config.width, config.height, i444),\n                    force_next_keyframe: false,')
    anchor = '    fn support_changing_quality(&self) -> bool {'
    once(anchor, '''    fn request_idr(&mut self) -> ResultType<bool> {
        self.force_next_keyframe = true;
        Ok(true)
    }

''' + anchor, marker='    fn request_idr(')
    once('''        call_aom!(aom_codec_encode(
            &mut self.ctx,''', '''        let flags: aom_enc_frame_flags_t = if self.force_next_keyframe { AOM_EFLAG_FORCE_KF as _ } else { 0 };
        call_aom!(aom_codec_encode(
            &mut self.ctx,''', marker='        let flags: aom_enc_frame_flags_t =')
    once('''            0,             // Flags
        ));

        Ok(EncodeFrames''', '''            flags,         // Consumed only when libaom accepts this input.
        ));
        self.force_next_keyframe = false;

        Ok(EncodeFrames''', marker='            flags,         // Consumed only when libaom accepts this input.')
    if text != original:
        path.write_bytes(text.encode('utf-8'))
