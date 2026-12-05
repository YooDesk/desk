"""Explicit, opt-in native NVENC reference-picture experiment. No wire changes."""
from pathlib import Path
from patch_nvenc_idr import replace


def patch_hwcodec(tree: Path):
    source = tree / "cpp/nv/nv_encode.cpp"
    replace(source, '#include "common.h"', '#include "common.h"\n#include <cstdlib>\n#include <atomic>')
    replace(source, "  NV_ENC_CONFIG encodeConfig_ = {0};", '''  NV_ENC_CONFIG encodeConfig_ = {0};
  bool reference_experiment_ = false;
  bool manual_references_ = false;
  bool reference_reported_ = false;
  uint64_t picture_index_ = 0;''')
    replace(source, "    gop_ = gop;", '''    gop_ = gop;
    const char *mode = std::getenv("DESK_ENGINE_NVENC_REFERENCE_MODE");
    reference_experiment_ = dataFormat_ == H264 && mode &&
        (strcmp(mode, "native") == 0 || strcmp(mode, "manual") == 0);
    manual_references_ = reference_experiment_ && strcmp(mode, "manual") == 0;''')
    replace(source, '''        NV_ENC_TUNING_INFO_LOW_LATENCY);''', '''        reference_experiment_ ? NV_ENC_TUNING_INFO_ULTRA_LOW_LATENCY : NV_ENC_TUNING_INFO_LOW_LATENCY);''')
    replace(source, "    CUdevice cuDevice = 0;", '''    if (reference_experiment_) {
      // Driver API interop queries require cuInit; loading its function table
      // alone does not initialize CUDA. Keep the actual adapter check below.
      auto initialized = cuda_dl_->cuInit(0);
      if (initialized != 0) {
        fprintf(stderr, "nvenc_reference_init_error {\\"stage\\":\\"cuInit\\",\\"status\\":%d}\\n", initialized);
        return false;
      }
    }
    CUdevice cuDevice = 0;''')
    anchor = "    pEnc_->CreateEncoder(&initializeParams);"
    replace(source, anchor, '''    if (reference_experiment_) {
      // Keep the existing SDK-selected budget, without reintroducing CBR filler.
      initializeParams.encodeConfig->rcParams.rateControlMode = NV_ENC_PARAMS_RC_VBR;
      initializeParams.encodeConfig->rcParams.maxBitRate = initializeParams.encodeConfig->rcParams.averageBitRate;
      // Advertise zero decoder reordering, not just a synchronous encoder call.
      initializeParams.encodeConfig->rcParams.zeroReorderDelay = 1;
      initializeParams.encodeConfig->encodeCodecConfig.h264Config.h264VUIParameters.bitstreamRestrictionFlag = 1;
      initializeParams.encodeConfig->encodeCodecConfig.h264Config.enableFillerDataInsertion = 0;
      if (manual_references_) {
        initializeParams.enablePTD = 0;
        initializeParams.encodeConfig->encodeCodecConfig.h264Config.maxNumRefFrames = 1;
      }
    }
''' + anchor + '''
    // The existing callback carries current-input time. Do not pretend it is an
    // output timestamp if a future profile starts buffering/reordering pictures.
    if (reference_experiment_ && pEnc_->GetEncoderBufferCount() != 1) return false;''')
    anchor = '''    picParams.inputTimeStamp = ms;
    pEnc_->EncodeFrame(vPacket);'''
    replace(source, anchor, '''    picParams.inputTimeStamp = ms;
    if (manual_references_) {
      const bool key = picture_index_ == 0;
      picParams.pictureType = key ? NV_ENC_PIC_TYPE_IDR : NV_ENC_PIC_TYPE_P;
      picParams.codecPicParams.h264PicParams.refPicFlag = key || picture_index_ % 2 == 0;
      picParams.codecPicParams.h264PicParams.displayPOCSyntax = static_cast<uint32_t>(picture_index_ * 2);
      // SDK 12.1 calls the old frameNumSyntax slot reserved3: keep it zero.
      if (key) picParams.encodePicFlags = NV_ENC_PIC_FLAG_OUTPUT_SPSPPS;
    }
    if (reference_experiment_) pEnc_->EncodeFrame(vPacket, &picParams);
    else pEnc_->EncodeFrame(vPacket);
    picture_index_++;
    if (reference_experiment_ && !reference_reported_ && !vPacket.empty() &&
        callback != util_encode::vram_encode_test_callback) {
      reference_reported_ = true;
      static std::atomic<unsigned> reports{0};
      if (reports.fetch_add(1, std::memory_order_relaxed) < 128)
        fprintf(stderr, "nvenc_reference_output {\\"manual\\":%s,\\"fps\\":%d,\\"zeroDelay\\":true}\\n",
            manual_references_ ? "true" : "false", framerate_);
    }''')
    replace(source, '''    params.reInitEncodeParams.encodeConfig->rcParams.averageBitRate =
        kbs * 1000;''', '''    params.reInitEncodeParams.encodeConfig->rcParams.averageBitRate =
        kbs * 1000;
    if (enc->reference_experiment_)
      params.reInitEncodeParams.encodeConfig->rcParams.maxBitRate = kbs * 1000;''')
    rust = tree / "src/vram/encode.rs"
    anchor = "    let inputs: Vec<EncodeContext> = natives"
    replace(rust, anchor, '''    // Probe the requested native H.264 backend instead of excluding it after
    // the first successful FFmpeg test for the same adapter/format.
    if matches!(std::env::var("DESK_ENGINE_NVENC_REFERENCE_MODE").as_deref(), Ok("native") | Ok("manual")) {
        natives.retain(|(driver, config)| config.format != crate::common::DataFormat::H264 || *driver == NV);
    }
''' + anchor)


def patch_rustdesk(tree: Path):
    source = tree / "libs/scrap/src/common/vram.rs"
    anchor = '''            .filter(|e| e.luid == device.luid)
            .collect();
        if v.len() > 0 {'''
    replace(source, anchor, anchor + '''
            // Explicit native-picture-control experiment, never a default driver change.
            if format == CodecFormat::H264 && matches!(
                std::env::var("DESK_ENGINE_NVENC_REFERENCE_MODE").as_deref(), Ok("native") | Ok("manual"))
            {
                return v.iter().find(|ctx| ctx.driver == Driver::NV).cloned();
            }
''')
    replace(source, '''            .vram_encode
            .drain(..)
            .filter(|c| c.driver == Driver::FFMPEG)''', '''            .vram_encode
            .drain(..)
            .filter(|c| {
                if matches!(std::env::var("DESK_ENGINE_NVENC_REFERENCE_MODE").as_deref(), Ok("native") | Ok("manual"))
                    && data_format == DataFormat::H264 { c.driver == Driver::NV }
                else { c.driver == Driver::FFMPEG }
            })''')
