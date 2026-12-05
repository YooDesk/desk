"""Carry private codec metadata beside the exact shared Arc<Message>."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def patch(tree: Path) -> None:
    for name in ['video_reference_messages', 'video_reference_service', 'video_reference_schedule']:
        source = (ROOT / 'scripts' / f'{name}.rs').read_bytes()
        target = tree / f'desk_adapter_{name}.rs'
        if not target.exists() or target.read_bytes() != source:
            target.write_bytes(source)
    path = tree / 'src/server/video_service.rs'
    original = path.read_text(encoding='utf-8')
    text = original
    old = '            send_conn_ids = sp.send_video_frame(msg);'
    new = '            send_conn_ids = sp.send_video_frame_shared(desk_adapter_video_reference_message(msg, encoder));'
    if new not in text:
        if text.count(old) != 1:
            raise RuntimeError('Review shared video metadata publication adapter')
        text = text.replace(old, new, 1)
    marker = 'mod desk_adapter_reference_messages '
    if marker not in text:
        text += '\nmod desk_adapter_reference_messages { include!("../../desk_adapter_video_reference_messages.rs"); }\n'
        text += 'include!("../../desk_adapter_video_reference_service.rs");\n'
    elif text.count(marker) != 1:
        raise RuntimeError('Duplicate shared metadata adapter')
    schedule_module = 'pub mod desk_adapter_reference_schedule { include!("../../desk_adapter_video_reference_schedule.rs"); }'
    if schedule_module not in text:
        text += '\n' + schedule_module + '\n'
    # One wrapper per shared encoder, not one cadence per viewer. Both live
    # capture and buffered/static-repeat inputs go through handle_one_frame.
    setup_anchor = '    let (mut encoder, encoder_cfg, codec_format, use_i444, recorder) = match setup_encoder('
    setup_new = '    let (encoder, encoder_cfg, codec_format, use_i444, recorder) = match setup_encoder('
    if setup_new not in text:
        if text.count(setup_anchor) != 1:
            raise RuntimeError('Review shared encoder reference setup')
        text = text.replace(setup_anchor, setup_new, 1)
    wrapper = '''    let mut encoder = DeskReferenceEncoder::new(encoder,
        sp.is_option_true(DESK_REFERENCE_CONTROL_OPTION))?;
'''
    anchor = '    #[cfg(feature = "vram")]\n    c.set_output_texture(encoder.input_texture());'
    if wrapper not in text:
        if text.count(anchor) != 1:
            raise RuntimeError('Review shared reference constructor placement')
        text = text.replace(anchor, wrapper + anchor, 1)
    handle = text.index('fn handle_one_frame(')
    end = text.index(') -> ResultType<static_refresh::FrameEncodeResult>', handle)
    signature = text[handle:end]
    if 'encoder: &mut DeskReferenceEncoder' not in signature:
        if signature.count('encoder: &mut Encoder,') != 1:
            raise RuntimeError('Review common input reference wrapper')
        text = text[:handle] + signature.replace('encoder: &mut Encoder,',
            'encoder: &mut DeskReferenceEncoder,', 1) + text[end:]
    service_text, service_original = text, original
    static = tree / 'src/server/video_service/static_refresh.rs'
    original = static.read_text(encoding='utf-8')
    text = original
    for old, new in [
        ('codec::{Encoder, EncoderCfg, BR_BALANCED, BR_BEST, BR_SPEED}',
         'codec::{EncoderCfg, BR_BALANCED, BR_BEST, BR_SPEED}'),
        ('codec::{EncoderApi, EncoderCfg, BR_BALANCED}',
         'codec::{Encoder, EncoderApi, EncoderCfg, BR_BALANCED}'),
        ('        encoder: &mut Encoder,', '        encoder: &mut impl super::DeskSharedInput,'),
        ('!encoder.latency_free()', '!encoder.as_encoder().latency_free()'),
        ('let result = encoder.encode_to_message(frame, ms);', 'let result = encoder.encode_input(frame, ms);'),
        ('if encoder.is_hardware() { encoder.disable(); }',
         'if encoder.as_encoder().is_hardware() { encoder.as_encoder().disable(); }'),
        ('let send_conn_ids = self.sp.send_video_frame(msg);',
         'let send_conn_ids = self.sp.send_video_frame_shared(super::desk_adapter_video_reference_message(msg, encoder.as_encoder()));'),
    ]:
        if new in text:
            continue
        if text.count(old) != 1:
            raise RuntimeError('Review static refinement reference wrapper')
        text = text.replace(old, new, 1)
    if text != original:
        static.write_bytes(text.encode('utf-8'))
    if service_text != service_original:
        path.write_bytes(service_text.encode('utf-8'))
