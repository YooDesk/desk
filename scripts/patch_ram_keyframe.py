"""Use FFmpeg's advertised H.264 forced-IDR capability without vendor/OS rules."""
from pathlib import Path


def edit(path, old, new):
    text = path.read_text(encoding='utf-8')
    if new in text:
        return
    if text.count(old) != 1:
        raise RuntimeError('Review pinned FFmpeg RAM keyframe adapter')
    path.write_bytes(text.replace(old, new, 1).encode('utf-8'))


def patch_hwcodec(tree: Path):
    source = tree / 'cpp/ffmpeg_ram/ffmpeg_ram_encode.cpp'
    edit(source, '  RamEncodeCallback callback_ = NULL;',
         '  RamEncodeCallback callback_ = NULL;\n  bool force_next_idr_ = false;')
    anchor = '  int set_bitrate(int kbs) {'
    edit(source, anchor, '''  int request_idr() {
    if (!c_) return AVERROR(EINVAL);
    // Probe the actual codec context, never its caller-visible name or the OS.
    if (c_->codec_id != AV_CODEC_ID_H264 || !c_->priv_data ||
        !av_opt_find(c_->priv_data, "forced-idr", NULL, 0, 0)) return 1;
    const int result = av_opt_set_int(c_->priv_data, "forced-idr", 1, 0);
    if (result < 0) return result;
    force_next_idr_ = true;
    return 0;
  }

''' + anchor)
    edit(source, '''    if ((ret = avcodec_send_frame(c_, frame)) < 0) {''', '''    const auto previous_type = frame->pict_type;
    if (force_next_idr_) frame->pict_type = AV_PICTURE_TYPE_I;
    ret = avcodec_send_frame(c_, frame);
    frame->pict_type = previous_type;
    // A rejected input did not consume the request. Accepted buffered input did.
    if (ret >= 0) force_next_idr_ = false;
    if (ret < 0) {''')
    anchor = 'extern "C" int ffmpeg_ram_set_bitrate(FFmpegRamEncoder *encoder, int kbs) {'
    edit(source, anchor, '''extern "C" int ffmpeg_ram_request_idr(FFmpegRamEncoder *encoder) {
  try {
    return encoder ? encoder->request_idr() : AVERROR(EINVAL);
  } catch (const std::exception &) {
    return AVERROR(EINVAL);
  }
}

''' + anchor)
    edit(tree / 'cpp/ffmpeg_ram/ffmpeg_ram_ffi.h',
         'int ffmpeg_ram_set_bitrate(void *encoder, int kbs);',
         'int ffmpeg_ram_request_idr(void *encoder);\nint ffmpeg_ram_set_bitrate(void *encoder, int kbs);')
    source = tree / 'src/ffmpeg_ram/encode.rs'
    edit(source, '        ffmpeg_ram_new_encoder, ffmpeg_ram_set_bitrate, CodecInfo, AV_NUM_DATA_POINTERS,',
         '        ffmpeg_ram_new_encoder, ffmpeg_ram_request_idr, ffmpeg_ram_set_bitrate, CodecInfo, AV_NUM_DATA_POINTERS,')
    anchor = '    pub fn set_bitrate(&mut self, kbs: i32) -> Result<(), ()> {'
    edit(source, anchor, '''    /// Queue one independently decodable H.264 key if the codec exposes it.
    pub fn request_idr(&mut self) -> Result<bool, ()> {
        match unsafe { ffmpeg_ram_request_idr(self.codec) } {
            0 => Ok(true),
            1 => Ok(false),
            _ => Err(()),
        }
    }

''' + anchor)


def patch_rustdesk(tree: Path):
    source = tree / 'libs/scrap/src/common/hwcodec.rs'
    anchor = '    fn bitrate(&self) -> u32 {'
    edit(source, anchor, '''    fn request_idr(&mut self) -> ResultType<bool> {
        self.encoder.request_idr().map_err(|_| anyhow!("direct keyframe request failed"))
    }

''' + anchor)
