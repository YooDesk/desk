"""Keep dynamic quality updates transactional without rebuilding the encoder."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def patch(tree: Path) -> None:
    def once(text, old, new):
        if new in text:
            return text
        if text.count(old) != 1:
            raise RuntimeError('Review pinned dynamic video quality update')
        return text.replace(old, new, 1)

    path = tree / 'libs/scrap/src/common/hwcodec.rs'
    original = path.read_text(encoding='utf-8')
    changed = once(original,
        '            self.encoder.set_bitrate(bitrate as _).ok();',
        '            self.encoder.set_bitrate(bitrate as _).map_err(|_| anyhow!("encoder bitrate update failed"))?;')
    if changed != original:
        path.write_text(changed, encoding='utf-8')

    path = tree / 'libs/scrap/src/common/vram.rs'
    original = path.read_text(encoding='utf-8')
    changed = once(original, '''            if self.encoder.set_bitrate((bitrate) as _).is_ok() {
                self.bitrate = bitrate;
            }''', '''            self.encoder.set_bitrate(bitrate as _).map_err(|code| anyhow!("encoder bitrate update failed: {}", code))?;
            self.bitrate = bitrate;''')
    if changed != original:
        path.write_text(changed, encoding='utf-8')

    path = tree / 'src/server/video_service.rs'
    original = path.read_text(encoding='utf-8')
    declaration = '    let mut quality_update = desk_adapter_video_quality_update::QualityUpdate::default();\n'
    changed = original.replace(declaration, '')
    # Preserve the pipeline adapter's contiguous initializer anchor. Clean up
    # an earlier draft that could cause the pipeline initializer to be repeated.
    metrics = '    let mut pipeline_metrics = desk_adapter_video_metrics::Metrics::new();\n'
    while metrics + metrics in changed:
        changed = changed.replace(metrics + metrics, metrics)
    pacing = '    let mut frame_pacer = desk_adapter_video_pacing::Pacer::new(VIDEO_QOS.lock().unwrap().encoder_fps() > 60);\n'
    changed = once(changed, pacing, pacing + declaration)
    changed = once(changed,
        '        check_qos(\n            &mut encoder,\n            &mut quality,',
        '        check_qos(\n            &mut encoder,\n            &mut quality_update,\n            &mut quality,')
    changed = once(changed,
        'fn check_qos(\n    encoder: &mut Encoder,\n    ratio: &mut f32,',
        'fn check_qos(\n    encoder: &mut Encoder,\n    quality_update: &mut desk_adapter_video_quality_update::QualityUpdate,\n    ratio: &mut f32,')
    changed = once(changed, '''    if *ratio != video_qos.ratio() {
        *ratio = video_qos.ratio();
        if encoder.support_changing_quality() {
            allow_err!(encoder.set_quality(*ratio));
            video_qos.store_bitrate(encoder.bitrate());
        } else {''', '''    if *ratio != video_qos.ratio() {
        let target = video_qos.ratio();
        if encoder.support_changing_quality() {
            if let Some(result) = quality_update.update(ratio, target, Instant::now(), |requested| -> ResultType<u32> {
                encoder.set_quality(requested)?;
                Ok(encoder.bitrate())
            }) {
                match result {
                    Ok(bitrate) => video_qos.store_bitrate(bitrate),
                    Err(error) => log::warn!("video quality update failed; retaining encoder: {error:#}"),
                }
            }
        } else {
            *ratio = target;''')
    module = '\nmod desk_adapter_video_quality_update { include!("../../desk_adapter_video_quality_update.rs"); }\n'
    if module not in changed:
        changed += module
    if changed != original:
        path.write_text(changed, encoding='utf-8')
    helper = tree / 'desk_adapter_video_quality_update.rs'
    content = (ROOT / 'scripts/video_quality_update.rs').read_bytes()
    if not helper.exists() or helper.read_bytes() != content:
        helper.write_bytes(content)


if __name__ == '__main__':
    import sys
    patch(Path(sys.argv[1]).resolve())
