//! One hardware-selection policy for the desktop SDK; upstream owns device selection.
use scrap::hwcodec::HwCodecConfig;

pub fn initialize() {
    // The embedded entry point does not run upstream core_main/server startup.
    // Start its real CPU sampler before the probe so codec_thread_num can use
    // the same load-aware policy as the standalone engine.
    #[cfg(windows)]
    let cpu_sample_deadline = {
        base::platform::windows::start_cpu_performance_monitor();
        std::time::Instant::now() + std::time::Duration::from_secs(3)
    };
    let software_only = std::env::var("YOODESK_VIDEO_ENCODER").as_deref() == Ok("software");
    let detected = if software_only {
        HwCodecConfig::default()
    } else {
        // Service deployments execute this on the desktop worker side; a local
        // in-process console uses the same upstream probe without an IPC server.
        serde_json::from_str(&scrap::hwcodec::check_available_hwcodec()).unwrap_or_default()
    };
    log::info!("Desk codec probe: hardware_ram={}", detected.ram_encode.len());
    HwCodecConfig::set(serde_json::to_string(&detected).unwrap_or_default());
    // This appends libx264/libx265 at lowest priority without dropping GPU candidates.
    librustdesk::video_service::register_software_encoders();
    #[cfg(windows)]
    {
        // PDH needs an initial two-second interval. Bound readiness even when
        // counters fail; upstream retains its conservative missing-sample policy.
        while base::platform::windows::cpu_uage_one_minute().is_none()
            && std::time::Instant::now() < cpu_sample_deadline
        {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scrap::codec::{Encoder, EncoderCfg, EncodingUpdate};
    use scrap::hwcodec::{HwRamEncoder, HwRamEncoderConfig};
    use scrap::raw_hwcodec::ffmpeg_ram::{CodecInfo, Priority};
    use base::message_proto::{supported_decoding::PreferCodec, SupportedDecoding};

    #[test]
    #[ignore = "explicit synthetic AV1 reference diagnosis; not production discard capability"]
    fn synthetic_av1_reference_updates_and_single_frame_omission() {
        use scrap::aom::*;
        // Observe the upstream thread choice at encoder creation, rather than
        // treating a later load-sensitive recommendation as the actual config.
        struct ThreadChoiceLogger;
        static THREAD_CHOICE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        static THREAD_LOGGER: ThreadChoiceLogger = ThreadChoiceLogger;
        impl log::Log for ThreadChoiceLogger {
            fn enabled(&self, _: &log::Metadata<'_>) -> bool { true }
            fn log(&self, record: &log::Record<'_>) {
                if record.target().ends_with("codec") {
                    if let Some((_, value)) = record.args().to_string().rsplit_once("codec thread: ") {
                        if let Ok(value) = value.parse::<usize>() {
                            THREAD_CHOICE.store(value, std::sync::atomic::Ordering::Relaxed);
                        }
                    }
                }
            }
            fn flush(&self) {}
        }
        struct Decoder(aom_codec_ctx_t,aom_codec_err_t);
        impl Decoder {
            fn new() -> Self {
                let mut context=aom_codec_ctx_t::default();
                let config=aom_codec_dec_cfg_t {threads:1,w:0,h:0,allow_lowbitdepth:1};
                assert_eq!(unsafe {aom_codec_dec_init_ver(&mut context,aom_codec_av1_dx(),
                    &config,0,AOM_DECODER_ABI_VERSION as _)},aom_codec_err_t::AOM_CODEC_OK);
                Self(context,aom_codec_err_t::AOM_CODEC_OK)
            }
            fn decode(&mut self,bytes:&[u8])->Option<Vec<u8>> {
                let status=unsafe {aom_codec_decode(&mut self.0,bytes.as_ptr(),bytes.len(),std::ptr::null_mut())};
                self.1=status;
                if status!=aom_codec_err_t::AOM_CODEC_OK {return None;}
                let mut iterator=std::ptr::null();
                let image=unsafe {aom_codec_get_frame(&mut self.0,&mut iterator)};
                if image.is_null(){return None;}
                let image=unsafe {&*image};let mut decoded=Vec::new();
                assert_eq!(image.bit_depth,8);
                for plane in 0..3 {
                    let horizontal=if plane==0 {0}else{image.x_chroma_shift};
                    let vertical=if plane==0 {0}else{image.y_chroma_shift};
                    let width=(image.d_w as usize).div_ceil(1usize<<horizontal);
                    let height=(image.d_h as usize).div_ceil(1usize<<vertical);
                    for y in 0..height {
                        let row=unsafe {std::slice::from_raw_parts(image.planes[plane].offset(y as isize*image.stride[plane] as isize),width)};
                        decoded.extend_from_slice(row);
                    }
                }
                Some(decoded)
            }
            fn control(&mut self,id:aom_dec_control_id)->(Option<i32>,String) {
                let mut value=0i32;
                let status=unsafe {aom_codec_control(&mut self.0,id as i32,&mut value as *mut i32)};
                ((status==aom_codec_err_t::AOM_CODEC_OK).then_some(value),format!("{status:?}"))
            }
        }
        impl Drop for Decoder {fn drop(&mut self){unsafe {aom_codec_destroy(&mut self.0);}}}
        let output=std::path::PathBuf::from(std::env::var_os("YOODESK_AV1_REFERENCE_REPORT").expect("explicit synthetic report required"));
        assert!(!output.exists(),"preserve prior evidence");
        let metrics_mode=std::env::var_os("YOODESK_AV1_REFERENCE_METRICS").is_some();
        let (width,height)=match std::env::var("YOODESK_AV1_REFERENCE_SIZE").as_deref() {
            Ok("1280x720")=>(1280usize,720usize),Ok("2560x1440")=>(2560,1440),
            Err(_)|Ok("128x128")=>(128,128),_=>panic!("unsupported synthetic size"),
        };
        let quality=std::env::var("YOODESK_AV1_REFERENCE_QUALITY").unwrap_or_else(|_|"1".into()).parse::<f32>().unwrap();
        assert!(quality.is_finite() && (1.0..=8.0).contains(&quality));
        if metrics_mode {
            log::set_logger(&THREAD_LOGGER).expect("metrics require a dedicated test process");
            log::set_max_level(log::LevelFilter::Info);
        }
        #[cfg(windows)]
        if metrics_mode {
            base::platform::windows::start_cpu_performance_monitor();
            let deadline=std::time::Instant::now()+std::time::Duration::from_secs(5);
            while base::platform::windows::cpu_uage_one_minute().is_none()&&std::time::Instant::now()<deadline {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            assert!(base::platform::windows::cpu_uage_one_minute().is_some());
        }
        let fixture_directory=std::env::var_os("YOODESK_AV1_REFERENCE_FIXTURE_DIR").map(std::path::PathBuf::from);
        if let Some(directory)=&fixture_directory {
            assert!(!directory.exists(),"preserve prior synthetic fixtures");
            std::fs::create_dir_all(directory).unwrap();
        }
        let nonreference_requested=std::env::var_os("YOODESK_AV1_REFERENCE_NONREFERENCE").is_some();
        let shared_schedule=std::env::var_os("YOODESK_AV1_REFERENCE_SHARED_SCHEDULE").is_some();
        assert!(!shared_schedule||nonreference_requested);
        let mut encoder=librustdesk::video_service::YoodeskReferenceEncoder::new(Encoder::new(EncoderCfg::AOM(AomEncoderConfig {
            width:width as _,height:height as _,quality,keyframe_interval:None,
        }),false).unwrap(),shared_schedule).unwrap();
        let actual_encoder_threads=THREAD_CHOICE.load(std::sync::atomic::Ordering::Relaxed);
        if metrics_mode {assert!(actual_encoder_threads>0,"upstream encoder thread choice was not observed");}
        let thread_recommendation=scrap::codec::codec_thread_num(64);
        let target_bitrate_kbps=encoder.codec.bitrate();
        let layout=encoder.yuvfmt();
        let mut pixels=vec![128u8;layout.stride.iter().sum::<usize>()*layout.h];
        let mut full=Decoder::new();let mut omitted=Decoder::new();let mut rows=Vec::new();
        let refresh_index=std::env::var_os("YOODESK_AV1_REFERENCE_REQUEST_IDR").map(|_|24usize);
        let long_sequence=std::env::var_os("YOODESK_AV1_REFERENCE_LONG_SEQUENCE").is_some();
        assert!(!long_sequence||nonreference_requested);
        let metric_frames=std::env::var("YOODESK_AV1_REFERENCE_METRIC_FRAMES").ok();
        let requested_frames=metric_frames.as_deref().unwrap_or("40").parse::<usize>().unwrap();
        assert!(matches!(requested_frames,40|600)&& (metric_frames.is_none()||metrics_mode),
            "explicit metric frame count requires metrics mode and 40 or 600 frames");
        let frame_count=if long_sequence {600}else{requested_frames};
        let mut fixtures=Vec::new();
        let mut measured_times=Vec::new();let mut measured_bytes=0usize;
        let mut measured_sse=[0u64;3];let mut measured_samples=[0u64;3];
        let mut expected_required_pts=None;
        if nonreference_requested&&!shared_schedule {assert!(encoder.codec.configure_non_reference().unwrap());}
        for index in 0..frame_count {
            let omit=(index==8||((long_sequence||metrics_mode)&&index>8&&index%3==2))&&(!metrics_mode||nonreference_requested);
            let request_key=refresh_index==Some(index)||(long_sequence&&refresh_index.is_some()&&index>24&&(index-24)%120==0);
            if index==1&&nonreference_requested {assert!(!encoder.codec.configure_non_reference().unwrap());}
            if omit&&nonreference_requested {
                if !shared_schedule {assert!(encoder.codec.request_non_reference().unwrap());}
                assert!(encoder.encode_to_message(scrap::EncodeInput::YUV(&[]),80).is_err(),
                    "rejected input must not consume the hint");
            }
            if request_key {
                assert!(encoder.codec.request_idr().unwrap());
                if nonreference_requested&&!shared_schedule {assert!(encoder.codec.request_non_reference().unwrap());}
            }
            for y in 0..height {for x in 0..width {
                pixels[y*layout.stride[0]+x]=((x*7+y*13+index*17+(x+index*3)/8*31)%220+16) as u8;
            }}
            for y in 0..height/2 {for x in 0..width/2 {
                pixels[layout.u+y*layout.stride[1]+x]=((x*3+y*5+index*11)%200+28) as u8;
                pixels[layout.v+y*layout.stride[2]+x]=((x*7+y*2+index*13)%200+28) as u8;
            }}
            let encode_started=std::time::Instant::now();
            let frame=encoder.encode_to_message(scrap::EncodeInput::YUV(&pixels),index as i64*10).unwrap();
            let encode_ms=encode_started.elapsed().as_secs_f64()*1000.0;
            let Some(base::message_proto::video_frame::Union::Av1s(frames))=frame.union else {panic!("expected AV1");};
            assert_eq!(frames.frames.len(),1);let encoded=&frames.frames[0];
            let output_reference=encoder.codec.output_reference(encoded.pts);
            if nonreference_requested {
                let info=output_reference.expect("explicit mode must expose current output metadata");
                assert_eq!(info.key,encoded.key);
                assert_eq!(info.required_predecessor_pts,if encoded.key {None}else{expected_required_pts});
                if !info.disposable {expected_required_pts=Some(encoded.pts);}
                assert!(encoder.codec.output_reference(encoded.pts+1).is_none(),"metadata must match exact output PTS");
            }else{assert!(output_reference.is_none(),"default output must not claim explicit references");}
            if let Some(directory)=&fixture_directory {
                let file=format!("av1-reference-{index:04}.bin");
                std::fs::write(directory.join(&file),&encoded.data).unwrap();
                fixtures.push(serde_json::json!({"file":file,"index":index,"ptsMs":index*10,
                    "key":encoded.key,"omitted":omit}));
            }
            let complete=full.decode(&encoded.data).expect("complete stream must decode");
            if metrics_mode&&index>=8 {
                measured_times.push(encode_ms);measured_bytes+=encoded.data.len();
                let mut decoded_offset=0;
                for (plane,offset) in [0,layout.u,layout.v].into_iter().enumerate() {
                    let plane_width=if plane==0 {width}else{width/2};
                    let plane_height=if plane==0 {height}else{height/2};
                    for y in 0..plane_height {for x in 0..plane_width {
                        let difference=i32::from(pixels[offset+y*layout.stride[plane]+x])-i32::from(complete[decoded_offset]);
                        measured_sse[plane]+=(difference*difference) as u64;decoded_offset+=1;
                    }}
                    measured_samples[plane]+=(plane_width*plane_height) as u64;
                }
                assert_eq!(decoded_offset,complete.len());
            }
            let (refreshed,refresh_status)=full.control(aom_dec_control_id::AOMD_GET_LAST_REF_UPDATES);
            if let Some(info)=output_reference {
                assert_eq!(info.disposable,refreshed==Some(0),"controlled metadata must match actual decoded reference updates");
            }
            let (used,used_status)=full.control(aom_dec_control_id::AOMD_GET_LAST_REF_USED);
            let after_omission=if omit {None}else{omitted.decode(&encoded.data)};
            rows.push(serde_json::json!({"index":index,"key":encoded.key,
                "outputReference":output_reference.map(|info|serde_json::json!({"key":info.key,
                    "disposable":info.disposable,"requiredPredecessorPts":info.required_predecessor_pts})),
                "refreshMask":refreshed,"refreshControlStatus":refresh_status,
                "usedMask":used,"usedControlStatus":used_status,"deliberatelyOmitted":omit,
                "omissionDecoderProducedImage":after_omission.is_some(),
                "omissionDecodeStatus":if omit {"notSubmitted".to_owned()}else{format!("{:?}",omitted.1)},
                "pixelsMatchCompleteDecode":after_omission.map(|value|value==complete)}));
        }
        assert!(rows[..8].iter().all(|row|row["pixelsMatchCompleteDecode"]==true));
        if nonreference_requested {
            assert!(rows.iter().filter(|row|row["deliberatelyOmitted"]==true).all(|row|row["refreshMask"]==0),
                "input hint alone is not discard proof");
            assert!(rows.iter().filter(|row|row["deliberatelyOmitted"]==false).all(|row|row["pixelsMatchCompleteDecode"]==true),
                "omission must preserve every decoded pixel plane");
        }
        if let Some(index)=refresh_index {
            assert_eq!(rows[index]["key"],true,"keyframe request wins over the non-reference hint");
            assert!(rows[index..].iter().filter(|row|row["deliberatelyOmitted"]==false)
                .all(|row|row["pixelsMatchCompleteDecode"]==true));
        }
        if let Some(directory)=&fixture_directory {
            std::fs::write(directory.join("manifest.json"),serde_json::to_vec_pretty(&serde_json::json!({
                "sourceScope":"synthetic-av1-reference","width":width,"height":height,
                "explicitReferenceControlConfigured":nonreference_requested,"frames":fixtures,
            })).unwrap()).unwrap();
        }
        let metrics=if metrics_mode {
            let mean=measured_times.iter().sum::<f64>()/measured_times.len() as f64;
            measured_times.sort_by(f64::total_cmp);
            Some(serde_json::json!({"warmupFrames":8,"measuredFrames":measured_times.len(),
                "targetBitrateKbps":target_bitrate_kbps,"threadRecommendation":thread_recommendation,
                "actualEncoderThreads":actual_encoder_threads,
                "encodeMeanMs":mean,"encodeP95Ms":measured_times[(measured_times.len()*95).div_ceil(100)-1],
                "encodedBytes":measured_bytes,"sourceSquaredError":measured_sse,"sourceSamples":measured_samples,
                "planePsnrDb":(0..3).map(|plane|if measured_sse[plane]==0 {None}else{
                    Some(10.0*(65025.0*measured_samples[plane] as f64/measured_sse[plane] as f64).log10())
                }).collect::<Vec<_>>(),"nominalPtsFps":100,"paced":false}))
        }else{None};
        std::fs::write(output,serde_json::to_vec_pretty(&serde_json::json!({
            "scope":"synthetic AOM encode/decode with optional explicit reference configuration; exact retained Y/U/V equality; metrics are short unpaced encode timing and source reconstruction PSNR, not equal-quality or production performance acceptance",
            "width":width,"height":height,"qualityRatio":quality,"metrics":metrics,
            "omittedIndex":8,"requestedKeyframeIndex":refresh_index,
            "nonreferenceHintRequested":nonreference_requested,"sharedReferenceSchedule":shared_schedule,
            "explicitReferenceControlConfigured":nonreference_requested,"rows":rows,
        })).unwrap()).unwrap();
    }

    #[test]
    #[ignore = "explicit synthetic AV1 throughput diagnosis; not desktop FPS acceptance"]
    fn synthetic_av1_wrapper_throughput() {
        use std::time::Instant;
        let output=std::path::PathBuf::from(std::env::var_os("YOODESK_AV1_THROUGHPUT_REPORT")
            .expect("explicit synthetic report path required"));
        assert!(!output.exists(),"preserve prior benchmark evidence");
        if let Some(parent)=output.parent() {std::fs::create_dir_all(parent).unwrap();}
        let monitor_requested = std::env::var_os("YOODESK_AV1_THROUGHPUT_CPU_MONITOR").is_some();
        let monitor_started = Instant::now();
        #[cfg(windows)]
        if monitor_requested {
            base::platform::windows::start_cpu_performance_monitor();
            while base::platform::windows::cpu_uage_one_minute().is_none()
                && monitor_started.elapsed() < std::time::Duration::from_secs(5)
            {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            assert!(base::platform::windows::cpu_uage_one_minute().is_some(),
                "real upstream CPU sample unavailable within diagnostic deadline");
        }
        let monitor_wait_ms = monitor_started.elapsed().as_secs_f64() * 1000.0;
        let mut results=Vec::new();
        for (width,height) in [(1280u32,720u32),(2560,1440)] {
          for textured in [false,true] {
            for quality in [1.0f32,2.0,8.0] {
                let thread_policy_before=scrap::codec::codec_thread_num(64);
                let mut encoder=Encoder::new(EncoderCfg::AOM(scrap::aom::AomEncoderConfig {
                    width,height,quality,keyframe_interval:None,
                }),false).unwrap();
                let thread_policy_after=scrap::codec::codec_thread_num(64);
                let target_kbps=encoder.codec.bitrate();
                let layout=encoder.yuvfmt();
                let mut pixels=vec![128u8;layout.stride.iter().sum::<usize>()*layout.h];
                let mut elapsed=Vec::new();let mut encoded_bytes=0usize;
                let mut generation_ms=0.0;
                for index in 0..72 {
                    let generation=Instant::now();
                    let left=index*23%(width as usize-128);
                    for y in 0..height as usize {
                        for x in 0..width as usize {
                            let checker=if (x/16+y/16)%2==0 {32}else{208};
                            pixels[y*layout.stride[0]+x]=if textured {
                                let column=((x+index*7)/4) as u32;
                                let row=(y/4) as u32;
                                let mut hash=column.wrapping_mul(0x9e3779b9)^row.wrapping_mul(0x85ebca6b);
                                hash^=hash>>16;hash=hash.wrapping_mul(0x7feb352d);hash^=hash>>15;
                                (16+hash%220) as u8
                            }else if x>=left&&x<left+128&&y>=64&&y<192 {
                                if (x+y+index)%8<4 {235}else{16}
                            }else{checker};
                        }
                    }
                    generation_ms+=generation.elapsed().as_secs_f64()*1000.0;
                    let started=Instant::now();
                    let video=encoder.encode_to_message(scrap::EncodeInput::YUV(&pixels),
                        (index as i64)*1000/144).unwrap();
                    let duration=started.elapsed().as_secs_f64()*1000.0;
                    let Some(base::message_proto::video_frame::Union::Av1s(frames))=video.union else {panic!("expected AV1");};
                    assert_eq!(frames.frames.len(),1);assert!(!frames.frames[0].data.is_empty());
                    if index>=8 {elapsed.push(duration);encoded_bytes+=frames.frames[0].data.len();}
                }
                let sum_ms=elapsed.iter().sum::<f64>();elapsed.sort_by(f64::total_cmp);
                results.push(serde_json::json!({"width":width,"height":height,"qualityRatio":quality,
                    "pattern":if textured {"scrolling-texture"}else{"checker-moving-box"},
                    "targetBitrateKbps":target_kbps,"warmupFrames":8,"measuredFrames":elapsed.len(),
                    "threadPolicyBefore":thread_policy_before,"threadPolicyAfter":thread_policy_after,
                    "encodeSumMs":sum_ms,"encodeMeanMs":sum_ms/elapsed.len() as f64,
                    "encodeP95Ms":elapsed[(elapsed.len()*95).div_ceil(100)-1],
                    "wrapperFramesPerSecond":elapsed.len() as f64*1000.0/sum_ms,
                    "encodedBytes":encoded_bytes,"syntheticGenerationMs":generation_ms}));
            }
          }
        }
        std::fs::write(output,serde_json::to_vec_pretty(&serde_json::json!({
            "scope":"synthetic grayscale moving-pattern encode_to_message timing only; includes native wrapper message construction; excludes capture, RGB conversion, transport, browser decode and visible presentation",
            "nominalPtsFps":144,"paced":false,
            "upstreamCpuMonitorRequested":monitor_requested,"monitorWaitMs":monitor_wait_ms,
            "threadPolicyNote":"recommendations sampled around construction; not direct observation of libaom context thread count",
            "qualityNote":"independent quality ratios, not equal-quality or production-bitrate comparisons",
            "results":results,
        })).unwrap()).unwrap();
    }

    #[test]
    fn av1_keyframe_requests_reuse_the_encoder_and_survive_rejected_input() {
        let mut encoder=Encoder::new(EncoderCfg::AOM(scrap::aom::AomEncoderConfig {
            width:64,height:64,quality:1.0,keyframe_interval:None,
        }),false).unwrap();
        let layout=encoder.yuvfmt();
        let pixels=vec![128u8;layout.stride.iter().sum::<usize>()*layout.h];
        let encode=|encoder:&mut Encoder,index:i64| {
            let video=encoder.encode_to_message(scrap::EncodeInput::YUV(&pixels),index*33).unwrap();
            let Some(base::message_proto::video_frame::Union::Av1s(frames))=video.union else {panic!("expected AV1");};
            assert_eq!(frames.frames.len(),1);assert!(!frames.frames[0].data.is_empty());
            frames.frames[0].key
        };
        assert!(encode(&mut encoder,0));
        assert!(!encode(&mut encoder,1));
        assert!(encoder.codec.request_idr().unwrap());
        assert!(encoder.codec.request_idr().unwrap());
        assert!(encoder.encode_to_message(scrap::EncodeInput::YUV(&[]),66).is_err());
        assert!(encode(&mut encoder,2),"rejected input must preserve the next-key request");
        for index in 3..8 {assert!(!encode(&mut encoder,index),"duplicate requests must not produce consecutive keys");}
        assert!(encoder.codec.request_idr().unwrap());
        assert!(encode(&mut encoder,8));assert!(!encode(&mut encoder,9));
    }

    #[test]
    fn av1_reference_metadata_requires_explicit_mode_and_current_output_pts() {
        for controlled in [false,true] {
            let mut encoder=Encoder::new(EncoderCfg::AOM(scrap::aom::AomEncoderConfig {
                width:64,height:64,quality:1.0,keyframe_interval:None,
            }),false).unwrap();
            assert!(encoder.codec.output_reference(0).is_none());
            if controlled {assert!(encoder.codec.configure_non_reference().unwrap());}
            else {assert!(!encoder.codec.request_non_reference().unwrap());}
            let layout=encoder.yuvfmt();
            let pixels=vec![128u8;layout.stride.iter().sum::<usize>()*layout.h];
            let mut parent=None;
            for index in 0..5i64 {
                if controlled&&(index==2||index==4) {assert!(encoder.codec.request_non_reference().unwrap());}
                if controlled&&index==4 {assert!(encoder.codec.request_idr().unwrap());}
                let frame=encoder.encode_to_message(scrap::EncodeInput::YUV(&pixels),index*10).unwrap();
                let Some(base::message_proto::video_frame::Union::Av1s(frames))=frame.union else {panic!("expected AV1");};
                assert_eq!(frames.frames.len(),1);let frame=&frames.frames[0];
                let info=encoder.codec.output_reference(frame.pts);
                if controlled {
                    let info=info.expect("explicit output metadata required");
                    assert_eq!(info.key,frame.key);
                    assert_eq!(info.disposable,index==2);
                    assert_eq!(info.required_predecessor_pts,if info.key {None}else{parent});
                    if !info.disposable {parent=Some(frame.pts);}
                }else{assert!(info.is_none());}
                assert!(encoder.codec.output_reference(index*10+1).is_none());
                if index>0 {assert!(encoder.codec.output_reference((index-1)*10).is_none());}
                assert!(!encoder.codec.configure_non_reference().unwrap(),"cannot switch reference mode mid-stream");
            }
            if controlled {assert!(encoder.codec.request_non_reference().unwrap());}
            assert!(encoder.encode_to_message(scrap::EncodeInput::YUV(&[]),60).is_err());
            assert!(encoder.codec.output_reference(40).is_none(),"rejected input invalidates old output metadata");
            assert!(encoder.codec.output_reference(60).is_none());
            encoder.encode_to_message(scrap::EncodeInput::YUV(&pixels),60).unwrap();
            if controlled {
                let info=encoder.codec.output_reference(60).unwrap();
                assert!(info.disposable,"rejected input must retain the hint");
                assert_eq!(info.required_predecessor_pts,parent);
            }else{assert!(encoder.codec.output_reference(60).is_none());}
        }
    }

    #[test]
    fn shared_reference_encoder_drives_actual_metadata_and_keeps_keyframe_priority() {
        for requested in [false,true] {
            let encoder=Encoder::new(EncoderCfg::AOM(scrap::aom::AomEncoderConfig {
                width:64,height:64,quality:1.0,keyframe_interval:None,
            }),false).unwrap();
            let mut encoder=librustdesk::video_service::YoodeskReferenceEncoder::new(encoder,requested).unwrap();
            let layout=encoder.yuvfmt();
            let pixels=vec![128u8;layout.stride.iter().sum::<usize>()*layout.h];
            let mut required=None;
            for index in 0..10i64 {
                if index==2 {assert!(encoder.encode_to_message(scrap::EncodeInput::YUV(&[]),index*10).is_err());}
                if index==8 {assert!(encoder.codec.request_idr().unwrap());}
                let video=if index%2==0 {
                    librustdesk::video_service::YoodeskSharedInput::encode_input(&mut encoder,scrap::EncodeInput::YUV(&pixels),index*10).unwrap()
                }else{encoder.encode_to_message(scrap::EncodeInput::YUV(&pixels),index*10).unwrap()};
                let info=encoder.codec.output_reference(index*10);
                if requested {
                    let info=info.unwrap();
                    assert_eq!(info.key,index==0||index==8);
                    assert_eq!(info.disposable,index%3==2&&index!=8);
                    assert_eq!(info.required_predecessor_pts,if info.key {None}else{required});
                    if !info.disposable {required=Some(index*10);}
                }else{assert!(info.is_none());}
                let mut message=base::message_proto::Message::new();message.set_video_frame(video);
                let shared=librustdesk::video_service::yoodesk_video_reference_message(message,&encoder);
                assert_eq!(librustdesk::video_service::yoodesk_video_reference_metadata(&shared,index*10),info);
                assert_eq!(librustdesk::video_service::yoodesk_video_reference_metadata(&shared.clone(),index*10),info);
            }
        }
    }

    #[test]
    fn shared_reference_encoder_keeps_unsupported_vp9_unknown() {
        let encoder=Encoder::new(EncoderCfg::VPX(scrap::vpxcodec::VpxEncoderConfig {
            width:64,height:64,quality:1.0,codec:scrap::vpxcodec::VpxVideoCodecId::VP9,keyframe_interval:None,
        }),false).unwrap();
        let mut encoder=librustdesk::video_service::YoodeskReferenceEncoder::new(encoder,true).unwrap();
        let layout=encoder.yuvfmt();let pixels=vec![128u8;layout.stride.iter().sum::<usize>()*layout.h];
        for index in 0..6 {
            encoder.encode_to_message(scrap::EncodeInput::YUV(&pixels),index*10).unwrap();
            assert!(encoder.codec.output_reference(index*10).is_none());
        }
    }

    #[test]
    fn shared_reference_sidecar_binds_exact_encoded_message_and_rejects_mismatch() {
        for controlled in [false,true] {
            let mut encoder=Encoder::new(EncoderCfg::AOM(scrap::aom::AomEncoderConfig {
                width:64,height:64,quality:1.0,keyframe_interval:None,
            }),false).unwrap();
            if controlled {assert!(encoder.codec.configure_non_reference().unwrap());}
            let layout=encoder.yuvfmt();
            let pixels=vec![128u8;layout.stride.iter().sum::<usize>()*layout.h];
            for index in 0..4i64 {
                if controlled&&index==2 {assert!(encoder.codec.request_non_reference().unwrap());}
                let video=encoder.encode_to_message(scrap::EncodeInput::YUV(&pixels),index*10).unwrap();
                let expected=encoder.codec.output_reference(index*10);
                let mut message=base::message_proto::Message::new();message.set_video_frame(video.clone());
                let shared=librustdesk::video_service::yoodesk_video_reference_message(message,&encoder);
                assert_eq!(librustdesk::video_service::yoodesk_video_reference_metadata(&shared,index*10),expected);
                assert_eq!(librustdesk::video_service::yoodesk_video_reference_metadata(&shared.clone(),index*10),expected);
                let unrelated=std::sync::Arc::new((*shared).clone());
                assert!(librustdesk::video_service::yoodesk_video_reference_metadata(&unrelated,index*10).is_none());
                assert!(librustdesk::video_service::yoodesk_video_reference_metadata(&shared,index*10+1).is_none());
                assert_eq!(std::sync::Arc::strong_count(&shared),1,"sidecar must not retain video payload");
                let mut altered=video;
                let Some(base::message_proto::video_frame::Union::Av1s(frames))=&mut altered.union else {panic!("expected AV1");};
                frames.frames[0].key=!frames.frames[0].key;
                let mut invalid=base::message_proto::Message::new();invalid.set_video_frame(altered);
                let invalid=librustdesk::video_service::yoodesk_video_reference_message(invalid,&encoder);
                assert!(librustdesk::video_service::yoodesk_video_reference_metadata(&invalid,index*10).is_none());
            }
        }
    }

    #[test]
    #[ignore = "synthetic codec artifacts require an explicit output directory"]
    fn export_synthetic_native_codecs_for_browser() {
        use protobuf::Message as _;
        let output=std::path::PathBuf::from(std::env::var_os("YOODESK_SYNTHETIC_CODEC_OUTPUT").expect("output directory required"));
        std::fs::create_dir_all(&output).unwrap();
        let mut manifest=Vec::new();
        let configurations=[
            ("h264",EncoderCfg::HWRAM(HwRamEncoderConfig {name:"libx264".into(),mc_name:None,width:64,height:64,quality:1.0,keyframe_interval:None,fps:30})),
            ("hevc",EncoderCfg::HWRAM(HwRamEncoderConfig {name:"libx265".into(),mc_name:None,width:64,height:64,quality:1.0,keyframe_interval:None,fps:30})),
            ("av1",EncoderCfg::AOM(scrap::aom::AomEncoderConfig {width:64,height:64,quality:1.0,keyframe_interval:None})),
        ];
        for (format,config) in configurations {
            let mut encoder=Encoder::new(config,false).unwrap();
            let layout=encoder.yuvfmt();
            let pixels=vec![128u8;layout.stride.iter().sum::<usize>()*layout.h];
            let mut files=Vec::new();let mut pictures=0;
            for index in 0..32 {
                if format=="av1" && index==16 {
                    assert!(encoder.codec.request_idr().unwrap());
                    assert!(encoder.codec.request_idr().unwrap());
                }
                let video=encoder.encode_to_message(scrap::EncodeInput::YUV(&pixels),index*33).unwrap();
                let mut message=base::message_proto::Message::new();message.set_video_frame(video);
                if super::super::encoded_pictures_from(&message).is_none() {continue;}
                let count=match &message.video_frame().union {
                    Some(base::message_proto::video_frame::Union::H264s(frames)) |
                    Some(base::message_proto::video_frame::Union::H265s(frames)) |
                    Some(base::message_proto::video_frame::Union::Av1s(frames)) => frames.frames.len(),
                    _=>panic!("unexpected synthetic format"),
                };
                pictures+=count;
                let file=format!("{format}-{index}.protobuf");
                std::fs::write(output.join(&file),message.write_to_bytes().unwrap()).unwrap();files.push(file);
            }
            assert!(!files.is_empty(),"native encoder must produce output");
            if format=="av1" {
                manifest.push(serde_json::json!({"format":format,"files":files[16..],"records":16,"width":64,"height":64,"freshKeyStart":true}));
            }
            let mut normalized=Vec::new();
            for pair in files.chunks(2) {
                let mut frames=base::message_proto::EncodedVideoFrames::new();
                for file in pair {
                    let message=base::message_proto::Message::parse_from_bytes(&std::fs::read(output.join(file)).unwrap()).unwrap();
                    match &message.video_frame().union {
                        Some(base::message_proto::video_frame::Union::H264s(pieces)) |
                        Some(base::message_proto::video_frame::Union::H265s(pieces)) |
                        Some(base::message_proto::video_frame::Union::Av1s(pieces)) => frames.frames.extend(pieces.frames.iter().cloned()),
                        _=>panic!("unexpected synthetic format"),
                    }
                }
                let wrap=|frames| {
                    let mut video=base::message_proto::VideoFrame::new();
                    match format {"h264"=>video.set_h264s(frames),"hevc"=>video.set_h265s(frames),_=>video.set_av1s(frames)}
                    let mut message=base::message_proto::Message::new();message.set_video_frame(video);message
                };
                let batch=wrap(frames);
                let split=super::super::encoded_pictures_from(&batch).unwrap();
                assert_eq!(split.len(),pair.len());
                for (data,key,pts,_) in split {
                    let mut frame=base::message_proto::EncodedVideoFrame::new();frame.data=data.into();frame.key=key;frame.pts=pts;
                    let mut frames=base::message_proto::EncodedVideoFrames::new();frames.frames.push(frame);
                    let file=format!("{format}-{}.protobuf",1000+normalized.len());
                    std::fs::write(output.join(&file),wrap(frames).write_to_bytes().unwrap()).unwrap();normalized.push(file);
                }
            }
            manifest.push(serde_json::json!({"format":format,"files":files,"records":pictures,"width":64,"height":64}));
            manifest.push(serde_json::json!({"format":format,"files":normalized,"records":pictures,"width":64,"height":64,"normalizedBatches":16}));
        }
        // Saturated synthetic colors expose a wrong YUV matrix which neutral
        // gray fixtures cannot detect. Use the production libyuv conversion.
        let mut encoder=Encoder::new(EncoderCfg::AOM(scrap::aom::AomEncoderConfig {
            width:64,height:64,quality:1.0,keyframe_interval:None,
        }),false).unwrap();
        let layout=encoder.yuvfmt();
        let mut files=Vec::new();let mut colors=Vec::new();
        for index in 0..27 {
            let rgb=[32+96*(index%3),32+96*((index/3)%3),32+96*((index/9)%3)].map(|v|v as u8);
            let bgra=[rgb[2],rgb[1],rgb[0],255].repeat(64*64);
            let mut pixels=vec![0u8;layout.stride.iter().sum::<usize>()*layout.h];
            let pointer=pixels.as_mut_ptr();
            let converted=unsafe {scrap::ARGBToI420(bgra.as_ptr(),256,
                pointer,layout.stride[0] as _,pointer.add(layout.u),layout.stride[1] as _,
                pointer.add(layout.v),layout.stride[1] as _,64,64)};
            assert_eq!(converted,0);
            let video=encoder.encode_to_message(scrap::EncodeInput::YUV(&pixels),index*33).unwrap();
            let mut message=base::message_proto::Message::new();message.set_video_frame(video);
            let file=format!("av1-{}.protobuf",2000+index);
            std::fs::write(output.join(&file),message.write_to_bytes().unwrap()).unwrap();
            files.push(file);colors.push(rgb);
        }
        manifest.push(serde_json::json!({"format":"av1","files":files,"records":27,"width":64,"height":64,"colors":colors,"colorTolerance":20}));
        std::fs::write(output.join("manifest.json"),serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
    }

    #[test]
    fn failed_hardware_retains_a_working_h264_software_encoder() {
        struct RestoreName(String);
        impl Drop for RestoreName {
            fn drop(&mut self) { *hbb_common::config::APP_NAME.write().unwrap() = self.0.clone(); }
        }
        let _restore = RestoreName(hbb_common::config::APP_NAME.read().unwrap().clone());
        *hbb_common::config::APP_NAME.write().unwrap() = format!("YooDeskCodecTest-{}", std::process::id());
        std::env::set_var("YOODESK_EMBEDDED_ENGINE", "1");
        let hardware = CodecInfo { name: "h264_nonexistent_nvenc".into(), priority: Priority::Best as i32, ..Default::default() };
        let config = HwCodecConfig { ram_encode: vec![hardware], ..Default::default() };
        HwCodecConfig::set(serde_json::to_string(&config).unwrap());
        librustdesk::video_service::register_software_encoders();
        Encoder::update(EncodingUpdate::Update(78901, SupportedDecoding { ability_h264: 1, prefer: PreferCodec::H264.into(), ..Default::default() }));
        assert_eq!(HwRamEncoder::try_get(scrap::CodecFormat::H264).unwrap().name, "h264_nonexistent_nvenc");
        let make = |name| EncoderCfg::HWRAM(HwRamEncoderConfig { name, mc_name: None, width: 64, height: 64, quality: 1.0, keyframe_interval: None, fps: 144 });
        assert!(Encoder::new(make("h264_nonexistent_nvenc".into()), false).is_err());
        assert_eq!(Encoder::negotiated_codec(), scrap::CodecFormat::H264);
        assert_eq!(HwRamEncoder::try_get(scrap::CodecFormat::H264).unwrap().name, "libx264");
        let mut software = Encoder::new(make("libx264".into()), false).unwrap();
        let layout = software.yuvfmt();
        let pixels = vec![128u8; layout.stride.iter().sum::<usize>() * layout.h];
        let encode = |encoder: &mut Encoder, start: i64, end: i64| {
            let mut keys = std::collections::BTreeSet::new();
            let mut deltas = 0;
            for index in start..end {
                let video = encoder.encode_to_message(scrap::EncodeInput::YUV(&pixels), index * 10).unwrap();
                if let Some(base::message_proto::video_frame::Union::H264s(frames)) = video.union {
                    for frame in frames.frames {
                        if frame.data.windows(4).any(|b| b[..3] == [0, 0, 1] && b[3] & 31 == 5) {
                            for parameter_set in [7, 8] {
                                assert!(frame.data.windows(4).any(|b| b[..3] == [0, 0, 1] && b[3] & 31 == parameter_set),
                                    "a fresh decoder needs in-band parameter sets with the IDR");
                            }
                            keys.insert(frame.pts);
                        } else if !frame.key { deltas += 1; }
                    }
                }
            }
            (keys.len(), deltas)
        };
        assert!(encode(&mut software, 0, 8).0 > 0, "software startup must emit a real IDR");
        assert!(software.codec.request_idr().unwrap());
        assert!(software.codec.request_idr().unwrap());
        let (keys, deltas) = encode(&mut software, 8, 32);
        assert_eq!(keys, 1, "repeated requests must coalesce into one actual IDR picture");
        assert!(deltas > 0, "later inputs must return to normal inter coding");
        assert!(unsafe { scrap::raw_hwcodec::ffmpeg_ram::ffmpeg_ram_request_idr(std::ptr::null_mut()) } < 0,
            "invalid handles must be errors, not supported/unsupported capability results");
        Encoder::update(EncodingUpdate::Remove(78901));
    }
}
