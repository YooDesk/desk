"""Request an actual H.264 NVENC IDR without replacing the encoder instance."""
from pathlib import Path


def replace(path: Path, old: str, new: str):
    text = path.read_text(encoding="utf-8")
    if new in text:
        return
    if text.count(old) != 1:
        raise RuntimeError("Review direct IDR adapter: " + str(path) + ": " + old[:70])
    path.write_bytes(text.replace(old, new, 1).encode("utf-8"))


def patch_hwcodec(tree: Path):
    source = tree / "cpp/ffmpeg_vram/ffmpeg_vram_encode.cpp"
    replace(source, '#include "desk_adapter_nvenc_input_pool.h"', '#include "desk_adapter_nvenc_input_pool.h"\n#include <atomic>')
    replace(source, "void lockContext(void *lock_ctx);", '''static void idr_diagnostic(const char *event) {
  static const bool enabled = std::getenv("DESK_ENGINE_IDR_DIAGNOSTICS") != nullptr;
  static std::atomic<unsigned> records{0};
  if (enabled && records.fetch_add(1, std::memory_order_relaxed) < 512)
    fprintf(stderr, "%s\\n", event);
}

void lockContext(void *lock_ctx);''')
    replace(source, "  bool has_frame_ = false;", "  bool has_frame_ = false;\n  bool pending_idr_ = false;")
    anchor = "    // util_encode::set_quality(c_->priv_data, encoder_->name_, Quality_Default);"
    replace(source, anchor, '''    // An I-picture alone is not necessarily an independently decodable IDR.
    if (encoder_->driver_ == EncoderDriver::NVENC && dataFormat_ == H264 &&
        av_opt_set_int(c_->priv_data, "forced-idr", 1, 0) < 0) return false;
''' + anchor)
    replace(source, "  int set_bitrate(int kbs) {", '''  int request_idr() {
    if (!c_ || !encoder_) return -1;
    if (encoder_->driver_ != EncoderDriver::NVENC || dataFormat_ != H264) return 1;
    pending_idr_ = true;
    return 0;
  }

  int set_bitrate(int kbs) {''')
    replace(source, "    frame_->pts = ms;", '''    frame_->pts = ms;
    // Every acquired pool slot is reset; an old forced-I flag must not repeat.
    frame_->pict_type = pending_idr_ ? AV_PICTURE_TYPE_I : AV_PICTURE_TYPE_NONE;''')
    anchor = "    auto start = util::now();\n    while (ret >= 0 && util::elapsed_ms(start) < ENCODE_TIMEOUT_MS) {"
    replace(source, anchor, '''    // Keep the request on send failure/EAGAIN; consume only an accepted input.
    // A delayed output packet does not mean the submitted request was rejected.
    if (pending_idr_) idr_diagnostic("nvenc_idr_input_accepted");
    pending_idr_ = false;
''' + anchor)
    anchor = "    if (pipelined_) {\n      if (!input_pool_.init(frame_, [this](AVFrame *f) {"
    replace(source, anchor, '''    if (encoder_->driver_ == EncoderDriver::NVENC && dataFormat_ == H264)
      idr_diagnostic("nvenc_idr_encoder_created");
''' + anchor)
    anchor = 'extern "C" {\nFFmpegVRamEncoder *ffmpeg_vram_new_encoder'
    replace(source, anchor, '''extern "C" {
int ffmpeg_vram_request_idr(FFmpegVRamEncoder *encoder) {
  return encoder ? encoder->request_idr() : -1;
}

FFmpegVRamEncoder *ffmpeg_vram_new_encoder''')
    header = tree / "cpp/ffmpeg_vram/ffmpeg_vram_ffi.h"
    replace(header, "int ffmpeg_vram_set_bitrate(void *encoder, int32_t kbs);",
            "int ffmpeg_vram_request_idr(void *encoder);\nint ffmpeg_vram_set_bitrate(void *encoder, int32_t kbs);")
    rust = tree / "src/vram/encode.rs"
    replace(rust, "    codec: *mut c_void,", "    codec: *mut c_void,\n    direct_idr: bool,")
    replace(rust, "                codec,\n                frames:",
            "                codec,\n                direct_idr: matches!(ctx.f.driver, FFMPEG),\n                frames:")
    replace(rust, "    pub fn set_framerate(&mut self, framerate: i32) -> Result<(), i32> {", '''    /// Only FFmpeg H.264 NVENC currently implements direct IDR requests.
    pub fn request_idr(&mut self) -> Result<bool, i32> {
        // Creation-time provenance is private; callers may mutate public ctx.
        if !self.direct_idr { return Ok(false); }
        match unsafe { ffmpeg::ffmpeg_vram_request_idr(self.codec) } {
            0 => Ok(true),
            1 => Ok(false),
            error => Err(error),
        }
    }

    pub fn set_framerate(&mut self, framerate: i32) -> Result<(), i32> {''')


def patch_rustdesk(tree: Path):
    codec = tree / "libs/scrap/src/common/codec.rs"
    # The AOM adapter inserts methods between request_idr and latency_free.
    # Recognize that final trait instead of inserting request_idr a second time.
    marker = "    fn request_idr(&mut self) -> ResultType<bool> { Ok(false) }"
    count = codec.read_text(encoding="utf-8").count(marker)
    if count > 1:
        raise RuntimeError("Duplicate encoder request_idr adapter")
    if count == 0:
        replace(codec, "    fn latency_free(&self) -> bool;", '''    // Unsupported codecs retain the existing encoder-rebuild refresh path.
    fn request_idr(&mut self) -> ResultType<bool> { Ok(false) }

    fn latency_free(&self) -> bool;''')
    vram = tree / "libs/scrap/src/common/vram.rs"
    replace(vram, "    fn bitrate(&self) -> u32 {", '''    fn request_idr(&mut self) -> ResultType<bool> {
        self.encoder.request_idr().map_err(|code| anyhow!("direct IDR request failed: {}", code))
    }

    fn bitrate(&self) -> u32 {''')
    service = tree / "src/server/video_service.rs"
    anchor = '''            if vs.source.is_monitor() {
                let _ = try_broadcast_display_changed(&sp, display_idx, &c, true);
            }
            log::info!("switch to refresh");
            bail!("SWITCH");'''
    previous = '''            if encoder.codec.request_idr()? {
                // The bridge has already fenced old frames and waits for a new key.
                // Preserve capture/encoder/QoS state while the accepted IDR is queued.
                sp.set_option_bool(OPTION_REFRESH, false);
                log::trace!("direct IDR queued");
            } else {
''' + anchor + '''
            }'''
    # Migrate only our earlier experimental adapter, never reinterpret upstream
    # OPTION_REFRESH (it can require a capture/encoder rebuild for other reasons).
    text = service.read_text(encoding="utf-8")
    if previous in text:
        service.write_bytes(text.replace(previous, anchor, 1).encode("utf-8"))
    replace(service, 'pub const OPTION_REFRESH: &\'static str = "refresh";',
            'pub const OPTION_REQUEST_IDR: &\'static str = "desk-adapter-request-idr";\npub const OPTION_REFRESH: &\'static str = "refresh";')
    init = '''    if sp.is_option_true(OPTION_REFRESH) {
        sp.set_option_bool(OPTION_REFRESH, false);
    }'''
    replace(service, init, init + '''
    // A newly initialized encoder already starts with an independently decodable key.
    if sp.is_option_true(OPTION_REQUEST_IDR) {
        sp.set_option_bool(OPTION_REQUEST_IDR, false);
    }''')
    if '        // Desk adapter shared subscriber recovery.' in service.read_text(encoding="utf-8"):
        return
    anchor = '        // On macOS, a refresh here would destroy a hardware encoder that has been fed a frame but'
    replace(service, anchor, '''        if sp.is_option_true(OPTION_REQUEST_IDR)
            && refresh_allowed(first_frame, encoder_warmed_up, encoder.latency_free())
        {
            sp.set_option_bool(OPTION_REQUEST_IDR, false);
            // An upstream hard refresh takes precedence. Unsupported codecs use
            // exactly the existing refresh path; actual request errors propagate.
            if !sp.is_option_true(OPTION_REFRESH) && !encoder.codec.request_idr()? {
                sp.set_option_bool(OPTION_REFRESH, true);
            }
        }
''' + anchor)
