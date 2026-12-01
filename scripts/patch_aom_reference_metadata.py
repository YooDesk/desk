"""Bind validated explicit reference control to actual AOM output key/PTS."""
from pathlib import Path


def patch(tree: Path) -> None:
    def edit(path, old, new, marker=None):
        text = path.read_text(encoding='utf-8')
        if marker is not None and marker in text:
            if text.count(marker) != 1:
                raise RuntimeError('Duplicate AOM reference metadata adapter marker')
            return
        if new in text:
            return
        if text.count(old) != 1:
            raise RuntimeError('Review pinned AOM reference metadata adapter')
        path.write_bytes(text.replace(old, new, 1).encode('utf-8'))

    common = tree / 'libs/scrap/src/common/codec.rs'
    edit(common, 'pub trait EncoderApi {', '''// Codec-owned metadata only; absent means retain reliable delivery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EncodedReferenceMetadata {
    pub key: bool,
    pub disposable: bool,
    pub required_predecessor_pts: Option<i64>,
}

pub trait EncoderApi {''')
    edit(common, '    fn configure_non_reference(&mut self) -> ResultType<bool> { Ok(false) }',
         '''    fn configure_non_reference(&mut self) -> ResultType<bool> { Ok(false) }

    fn output_reference(&self, _pts: i64) -> Option<EncodedReferenceMetadata> { None }''')
    source = tree / 'libs/scrap/src/common/aom.rs'
    edit(source, '    input_started: bool,', '''    input_started: bool,
    output_references: std::collections::VecDeque<(i64, crate::codec::EncodedReferenceMetadata)>,
    last_required_pts: Option<i64>,''')
    edit(source, '                    input_started: false,', '''                    input_started: false,
                    output_references: std::collections::VecDeque::new(),
                    last_required_pts: None,''')
    edit(source, '    fn support_changing_quality(&self) -> bool {', '''    fn output_reference(&self, pts: i64) -> Option<crate::codec::EncodedReferenceMetadata> {
        if !self.reference_control { return None; }
        self.output_references.iter().rev().find(|(output_pts, _)| *output_pts == pts)
            .map(|(_, info)| *info)
    }

    fn support_changing_quality(&self) -> bool {''', marker='    fn output_reference(')
    edit(source, '        if !self.reference_control { return None; }',
         '        if !self.reference_control || self.output_references.len() != 1 { return None; }')
    edit(source, '        let mut frames = Vec::new();',
         '        self.output_references.clear();\n        let mut frames = Vec::new();')
    edit(source, '        let bpp = if self.i444 { 24 } else { 12 };',
         '        self.output_references.clear();\n        let bpp = if self.i444 { 24 } else { 12 };')
    edit(source, '        let flags: aom_enc_frame_flags_t = if self.force_next_keyframe {',
         '''        let nonreference_input = self.reference_control && self.force_next_nonreference && !self.force_next_keyframe;
        let flags: aom_enc_frame_flags_t = if self.force_next_keyframe {''')
    edit(source, '''            ctx: &mut self.ctx,
            iter: ptr::null(),
        })
    }

    #[inline]''', '''            ctx: &mut self.ctx,
            iter: ptr::null(),
            reference_control: self.reference_control,
            output_references: &mut self.output_references,
            last_required_pts: &mut self.last_required_pts,
        })
    }

    #[inline]''', marker='            output_references: &mut self.output_references,')
    edit(source, '            reference_control: self.reference_control,',
         '            reference_control: self.reference_control,\n            nonreference_input,\n            input_pts: pts,')
    edit(source, '''pub struct EncodeFrames<'a> {
    ctx: &'a mut aom_codec_ctx_t,
    iter: aom_codec_iter_t,
}''', '''pub struct EncodeFrames<'a> {
    ctx: &'a mut aom_codec_ctx_t,
    iter: aom_codec_iter_t,
    reference_control: bool,
    output_references: &'a mut std::collections::VecDeque<(i64, crate::codec::EncodedReferenceMetadata)>,
    last_required_pts: &'a mut Option<i64>,
}''', marker="    output_references: &'a mut std::collections::VecDeque<")
    edit(source, '    reference_control: bool,\n    output_references:',
         '    reference_control: bool,\n    nonreference_input: bool,\n    input_pts: i64,\n    output_references:')
    edit(source, '                    let f = &(*pkt).data.frame;', '''                    let f = &(*pkt).data.frame;
                    if self.reference_control {
                        let key = (f.flags & AOM_FRAME_IS_KEY) != 0;
                        let disposable = !key && (f.flags & AOM_FRAME_IS_DROPPABLE) != 0;
                        let parent = if key { None } else { *self.last_required_pts };
                        // The configured one-slot chain references the last required
                        // output. Unknown initialization stays reliable/unknown.
                        if key || parent.is_some() {
                            if self.output_references.len() == 16 { self.output_references.pop_front(); }
                            self.output_references.push_back((f.pts, crate::codec::EncodedReferenceMetadata {
                                key, disposable, required_predecessor_pts: parent,
                            }));
                        }
                        if !disposable { *self.last_required_pts = Some(f.pts); }
                    }''', marker='                            self.output_references.push_back((f.pts,')
    edit(source, '                        let disposable = !key && (f.flags & AOM_FRAME_IS_DROPPABLE) != 0;',
         '''                        // AV1 does not set AOM_FRAME_IS_DROPPABLE here. Use the
                        // explicit all-slot refresh configuration accepted for this
                        // input, bound to actual output PTS and keyframe override.
                        let disposable = !key && self.nonreference_input && f.pts == self.input_pts;''')
    edit(source, '''                        }
                        if !disposable { *self.last_required_pts = Some(f.pts); }''',
         '''                            if !disposable { *self.last_required_pts = Some(f.pts); }
                        }''')
    edit(source, '                        if key || parent.is_some() {',
         '                        if f.pts == self.input_pts && (key || parent.is_some()) {')
    edit(source, '''                            if !disposable { *self.last_required_pts = Some(f.pts); }
                        }''', '''                            if !disposable { *self.last_required_pts = Some(f.pts); }
                        } else {
                            *self.last_required_pts = None;
                        }''')
    edit(source, '''        if frames.len() > 0 {
            Ok(Self::create_video_frame(frames))''', '''        if frames.len() != 1 {
            self.output_references.clear();
            self.last_required_pts = None;
        }
        if frames.len() > 0 {
            Ok(Self::create_video_frame(frames))''')
