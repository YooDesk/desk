"""Request a shared keyframe for new viewers without rebuilding capable encoders."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MARKER = '        // Desk adapter shared subscriber recovery.'


def patch(tree: Path) -> None:
    def once(text, old, new):
        if new in text:
            return text
        if text.count(old) != 1:
            raise RuntimeError('Review pinned shared subscriber refresh')
        return text.replace(old, new, 1)

    path = tree / 'src/server/video_service.rs'
    original = path.read_text(encoding='utf-8')
    changed = original
    start = MARKER if MARKER in changed else '        if sp.is_option_true(OPTION_REQUEST_IDR)\n'
    end = '        if codec_format != Encoder::negotiated_codec() {'
    if changed.count(start) != 1 or changed.count(end) != 1:
        raise RuntimeError('Review shared refresh control region')
    begin, finish = changed.index(start), changed.index(end)
    changed = changed[:begin] + '''        // Desk adapter shared subscriber recovery.
        // Promotion precedes encoding; each bridge still waits for a real key.
        sp.snapshot(|_| {
            if encoder_warmed_up {
                sp.set_option_bool(OPTION_REQUEST_IDR, true);
            }
            Ok(())
        })?;
        if sp.is_option_true(OPTION_REQUEST_IDR)
            && refresh_allowed(first_frame, encoder_warmed_up, encoder.latency_free())
        {
            sp.set_option_bool(OPTION_REQUEST_IDR, false);
            if !sp.is_option_true(OPTION_REFRESH) {
                if encoder.codec.request_idr()? {
                    static_refresh.request_keyframe();
                    log::info!("shared keyframe requested without encoder rebuild");
                } else {
                    sp.set_option_bool(OPTION_REFRESH, true);
                }
            }
        }
        // Keep hard capture/codec resets and unsupported-IDR fallback intact.
        if sp.is_option_true(OPTION_REFRESH)
            && refresh_allowed(first_frame, encoder_warmed_up, encoder.latency_free())
        {
            if vs.source.is_monitor() {
                let _ = try_broadcast_display_changed(&sp, display_idx, &c, true);
            }
            log::info!("switch to refresh");
            bail!("SWITCH");
        }
''' + changed[finish:]
    changed = once(changed, '''    sp.snapshot(|sps| {
        // so that new sub and old sub share the same encoder after switch
        if sps.has_subscribes() {
            log::info!("switch due to new subscriber");
            bail!("SWITCH");
        }
        Ok(())
    })?;''', '    // Shared subscriber admission happens before the common IDR decision.')
    changed = once(changed, '''fn refresh_allowed(unfed: bool, warmed_up: bool, latency_free: bool) -> bool {
    // Only VideoToolbox has been seen to need this; other platforms keep refreshing as before.
    !cfg!(target_os = "macos") || unfed || warmed_up || latency_free
}''', '''fn refresh_allowed(unfed: bool, warmed_up: bool, latency_free: bool) -> bool {
    desk_adapter_video_refresh_gate::allowed(unfed, warmed_up, latency_free)
}''')
    changed = once(changed, '''        // Deferred on macOS only; everywhere else a refresh is always allowed.
        assert_eq!(
            refresh_allowed(false, false, false),
            !cfg!(target_os = "macos")
        );''', '''        // Buffered warm-up is protected on every platform.
        assert!(!refresh_allowed(false, false, false));''')
    changed = once(changed, '''                    &mut frame_controller,
                )?;''', '''                    &mut frame_controller,
                )?;
                encoder_warmed_up |= static_refresh.has_output();''')
    module = '\nmod desk_adapter_video_refresh_gate { include!("../../desk_adapter_video_refresh_gate.rs"); }\n'
    if module not in changed:
        changed += module
    if changed != original:
        path.write_text(changed, encoding='utf-8')

    path = tree / 'src/server/video_service/static_refresh.rs'
    original = path.read_text(encoding='utf-8')
    changed = once(original, '''            self.sp.snapshot(|sps| {
                if sps.has_subscribes() && !self.warming_up {
                    bail!("SWITCH");
                }
                Ok(())
            })?;''', '            // Shared subscriber admission happens in the capture loop.')
    anchor = '    pub(super) fn try_encode(\n'
    changed = once(changed, anchor, '''    pub(super) fn request_keyframe(&mut self) {
        // Reuse only the already-owned source. Preserve failure counters and
        // source validity; an IDR request is not evidence of encoder recovery.
        self.repeat_output_counter = 0;
        self.repeat_output_limit = 0;
    }

    pub(super) fn has_output(&self) -> bool {
        self.repeat_output_counter > 0
    }

''' + anchor)
    # Refinement-only unit fixtures must model admission by their new caller.
    old = '        sp.on_subscribe(ConnInner::new(1, None, Some(tx)));'
    new = old + '\n        sp.snapshot(|_| Ok(())).unwrap();'
    if changed.count(new) != 2:
        if new in changed or changed.count(old) != 2:
            raise RuntimeError('Review static refinement subscriber fixtures')
        changed = changed.replace(old, new)
    if changed != original:
        path.write_text(changed, encoding='utf-8')
    helper = tree / 'desk_adapter_video_refresh_gate.rs'
    content = (ROOT / 'scripts/video_refresh_gate.rs').read_bytes()
    if not helper.exists() or helper.read_bytes() != content:
        helper.write_bytes(content)


if __name__ == '__main__':
    import sys
    patch(Path(sys.argv[1]).resolve())
