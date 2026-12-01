"""Opt-in explicit AOM reference control; validate output before classification."""
from pathlib import Path


def patch(tree: Path) -> None:
    def edit(path, old, new):
        text = path.read_text(encoding='utf-8')
        if new in text:
            return
        if text.count(old) != 1:
            raise RuntimeError('Review pinned AOM non-reference hint adapter')
        path.write_bytes(text.replace(old, new, 1).encode('utf-8'))

    common = tree / 'libs/scrap/src/common/codec.rs'
    edit(common, '    fn request_idr(&mut self) -> ResultType<bool> { Ok(false) }',
         '''    fn request_idr(&mut self) -> ResultType<bool> { Ok(false) }

    // Accepted input hint only, not proof that an output is safely disposable.
    // Unsupported encoders and all existing callers retain their old behavior.
    fn request_non_reference(&mut self) -> ResultType<bool> { Ok(false) }''')
    edit(common, '    fn request_non_reference(&mut self) -> ResultType<bool> { Ok(false) }',
         '''    fn request_non_reference(&mut self) -> ResultType<bool> { Ok(false) }

    // Must be configured before the first accepted input. Output still needs
    // validated dependency metadata before transport may discard it.
    fn configure_non_reference(&mut self) -> ResultType<bool> { Ok(false) }''')
    source = tree / 'libs/scrap/src/common/aom.rs'
    edit(source, '    force_next_keyframe: bool,',
         '    force_next_keyframe: bool,\n    force_next_nonreference: bool,')
    edit(source, '                    force_next_keyframe: false,',
         '                    force_next_keyframe: false,\n                    force_next_nonreference: false,')
    edit(source, '    force_next_nonreference: bool,',
         '    force_next_nonreference: bool,\n    reference_control: bool,\n    input_started: bool,')
    edit(source, '                    force_next_nonreference: false,',
         '                    force_next_nonreference: false,\n                    reference_control: false,\n                    input_started: false,')
    bare_method = '''    fn request_non_reference(&mut self) -> ResultType<bool> {
        self.force_next_nonreference = true;
        Ok(true)
    }

'''
    # Migrate the earlier hint-only diagnostic adapter without duplicating it.
    text = source.read_text(encoding='utf-8')
    if 'if !self.reference_control { return Ok(false); }' in text and bare_method in text:
        if text.count(bare_method) != 1:
            raise RuntimeError('Review prior non-reference diagnostic adapter')
        source.write_bytes(text.replace(bare_method, '', 1).encode('utf-8'))
    if '    fn request_non_reference(' not in source.read_text(encoding='utf-8'):
        edit(source, '    fn support_changing_quality(&self) -> bool {',
             bare_method + '''    fn support_changing_quality(&self) -> bool {''')
    edit(source, '''    fn request_non_reference(&mut self) -> ResultType<bool> {
        self.force_next_nonreference = true;''', '''    fn configure_non_reference(&mut self) -> ResultType<bool> {
        if self.input_started { return Ok(false); }
        self.reference_control = true;
        Ok(true)
    }

    fn request_non_reference(&mut self) -> ResultType<bool> {
        if !self.reference_control { return Ok(false); }
        self.force_next_nonreference = true;''')
    edit(source, '        let flags: aom_enc_frame_flags_t = if self.force_next_keyframe { AOM_EFLAG_FORCE_KF as _ } else { 0 };',
         '''        let flags: aom_enc_frame_flags_t = if self.force_next_keyframe {
            AOM_EFLAG_FORCE_KF as _
        } else if self.force_next_nonreference {
            (AOM_EFLAG_NO_UPD_LAST | AOM_EFLAG_NO_UPD_GF | AOM_EFLAG_NO_UPD_ARF | AOM_EFLAG_NO_UPD_ENTROPY) as _
        } else { 0 };''')
    if '            let mut refs = aom_svc_ref_frame_config_t {' not in source.read_text(encoding='utf-8'):
        edit(source, '        let flags: aom_enc_frame_flags_t = if self.force_next_keyframe {',
             '''        if self.reference_control {
            // Explicit one-slot reference chain. Non-reference inputs refresh
            // no slots; keyframes keep their codec-defined refresh semantics.
            let mut refs = aom_svc_ref_frame_config_t {
                reference: [1, 0, 0, 0, 0, 0, 0], ref_idx: [0; 7], refresh: [0; 8],
            };
            refs.refresh[0] = i32::from(!self.force_next_nonreference || self.force_next_keyframe);
            call_aom!(aom_codec_control(&mut self.ctx,
                aome_enc_control_id::AV1E_SET_SVC_REF_FRAME_CONFIG as _,
                &mut refs as *mut aom_svc_ref_frame_config_t));
        }
        let flags: aom_enc_frame_flags_t = if self.force_next_keyframe {''')
    edit(source, '        self.force_next_keyframe = false;',
         '        self.force_next_keyframe = false;\n        self.force_next_nonreference = false;')
    edit(source, '        self.force_next_nonreference = false;',
         '        self.force_next_nonreference = false;\n        self.input_started = true;')
