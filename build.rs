// 从仓库内冻结的 RustDesk 端侧消息快照生成 protobuf 类型。
//
// 快照位于 protocol/rustdesk/message-v1.proto，由 protocol/sources.json 固定来源提交与摘要；
// 这里只读取快照，不依赖 references/ 下的 RustDesk 工作树，也不引入其服务端或 UI 代码。

#[path = "frontend/rust/brand_build.rs"]
mod brand_build;
fn main() {
    println!(r#"cargo:rustc-check-cfg=cfg(backend_role, values("host", "desk", "remote"))"#);
    println!(r#"cargo:rustc-cfg=backend_role="desk""#);
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        println!("cargo:rustc-cdylib-link-arg=-Wl,--exclude-libs,ALL");
        println!("cargo:rustc-cdylib-link-arg=-Wl,-z,defs");
    }

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let logo = brand_build::configure(root);
    brand_build::configure_library_resources(root, &logo);
    let proto_dir = root.join("frontend/protocol/rustdesk");
    let proto = proto_dir.join("message-v1.proto");
    assert!(
        proto.exists(),
        "缺少冻结的 RustDesk 消息快照: {}",
        proto.display()
    );

    let out = std::path::Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("protos");
    std::fs::create_dir_all(&out).expect("创建 protobuf 输出目录");
    protobuf_codegen::Codegen::new()
        .pure()
        .out_dir(&out)
        .inputs([proto])
        .include(&proto_dir)
        .run()
        .expect("生成 RustDesk 端侧消息类型失败");
    println!("cargo:rerun-if-changed={}", proto_dir.display());

    link_engine(&logo);
}

fn verify_engine_brand(library: &std::path::Path, logo: &std::path::Path) {
    use sha2::{Digest, Sha256};

    let filename = library.file_name().unwrap().to_string_lossy();
    let record = library.with_file_name(format!("{filename}.brand.json"));
    println!("cargo:rerun-if-changed={}", record.display());
    let metadata: serde_json::Value = serde_json::from_slice(
        &std::fs::read(&record).expect("Rebuild the Desk engine with scripts/build_engine.py"),
    )
    .expect("Invalid Desk engine brand record");
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let product_id = std::fs::read_to_string(out.join("product-id")).expect("Compiled product ID");
    assert_eq!(metadata["product_id"].as_str(), Some(product_id.as_str()), "Desk engine was built for a different product ID");
    let definition = std::env::var_os("PRODUCT_BRAND_FILE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("frontend/product.json"));
    for (field, path) in [("definition", definition.as_path()), ("logo", logo)] {
        let checksum = format!("{:x}", Sha256::digest(std::fs::read(path).expect("Read selected brand input")));
        assert_eq!(metadata["brand_inputs"][field].as_str(), Some(checksum.as_str()),
            "Desk engine {field} differs from the selected brand; rebuild the static library");
    }
    let mut hasher = Sha256::new();
    std::io::copy(&mut std::fs::File::open(library).unwrap(), &mut hasher)
        .expect("Read Desk engine static library");
    let checksum = format!("{:x}", hasher.finalize());
    assert_eq!(metadata["sha256"].as_str(), Some(checksum.as_str()), "Desk engine checksum mismatch; rebuild the static library");
}

/// 链接 `desk-engine` 子 crate 产出的静态库（feature `desk-engine`）。
///
/// 子 crate 有自己的 workspace 与锁文件，Cargo 无法把它当作普通的 path 依赖
/// （RustDesk 的 fork 依赖会与主 crate 冲突）。因此先由 `scripts/build_engine.py`
/// 单独构建它，这里只负责把产物和它的原生依赖接进链接行。
fn link_engine(logo: &std::path::Path) {
    if std::env::var_os("CARGO_FEATURE_DESK_ENGINE").is_none() {
        return;
    }
    let manifest = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rerun-if-env-changed=DESK_ENGINE_LIB_DIR");
    let lib_dir = std::env::var_os("DESK_ENGINE_LIB_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| manifest.join("desk-engine").join("target").join("release"));
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap();
    let library = lib_dir.join(if target_os == "windows" {
        "desk_engine.lib"
    } else {
        "libdesk_engine.a"
    });
    assert!(
        library.exists(),
        "desk-engine 静态库不存在：{}\n先运行：python -I scripts/build_engine.py",
        library.display()
    );
    verify_engine_brand(&library, logo);
    // The staged RustDesk patches can change without a Desk crate revision.
    // Refuse an older engine instead of silently relinking stale capture QoS.
    let built_at = std::fs::metadata(&library).unwrap().modified().unwrap();
    for relative in [
        "frontend/rust/product_env.rs",
        "desk-engine/src/endpoint.rs",
        "desk-engine/src/lib.rs",
        "src/desk/control_keys.rs",
        "desk-engine/src/video_bridge.rs",
        "desk-engine/src/video_reference_map.rs",
        "desk-engine/include/desk_engine_v3.h",
        "desk-engine/src/video_codec.rs",
        "desk-engine/src/video_negotiation.rs",
        "desk-engine/src/video_window.rs",
        "desk-engine/src/video_feedback.rs",
        "desk-engine/src/video_metrics.rs",
        "scripts/video_pipeline_metrics.rs",
        "scripts/video_pipeline_output.rs",
        "scripts/video_capture_timeout.rs",
        "scripts/video_capture_priority.rs",
        "scripts/patch_hwcodec.py",
        "scripts/patch_nvenc_pipeline.py",
        "scripts/patch_nvenc_idr.py",
        "scripts/patch_nvenc_reference.py",
        "scripts/patch_video_pipeline.py",
        "engine-patches/nvenc_input_pool.h",
        "scripts/video_pipeline_pacing.rs",
        "scripts/video_codec_tag.rs",
        "scripts/video_quality_update.rs",
        "scripts/video_refresh_gate.rs",
        "scripts/patch_video_quality.py",
        "scripts/patch_video_subscriber.py",
        "scripts/patch_ram_keyframe.py",
        "scripts/patch_aom_keyframe.py",
        "scripts/patch_aom_nonreference.py",
        "scripts/patch_aom_reference_metadata.py",
        "scripts/patch_video_reference_messages.py",
        "scripts/video_reference_messages.rs",
        "scripts/video_reference_service.rs",
        "scripts/video_reference_schedule.rs",
        "artifacts/rustdesk-engine-src/desk_adapter_video_reference_schedule.rs",
        "artifacts/rustdesk-engine-src/desk_adapter_video_reference_service.rs",
        "scripts/patch_aom_colors.py",
        "artifacts/rustdesk-engine-src/libs/scrap/src/common/aom.rs",
        "artifacts/rustdesk-engine-src/desk_adapter_video_quality_update.rs",
        "artifacts/rustdesk-engine-src/desk_adapter_video_refresh_gate.rs",
        "artifacts/rustdesk-engine-src/src/server/video_service/static_refresh.rs",
        "artifacts/hwcodec-patched/cpp/ffmpeg_ram/ffmpeg_ram_encode.cpp",
        "artifacts/hwcodec-patched/cpp/ffmpeg_ram/ffmpeg_ram_ffi.h",
        "artifacts/hwcodec-patched/src/ffmpeg_ram/encode.rs",
        "scripts/frame_wait.rs",
        "artifacts/rustdesk-engine-src/desk_adapter_frame_wait.rs",
        "artifacts/rustdesk-engine-src/src/server/video_qos.rs",
        "artifacts/rustdesk-engine-src/src/server/video_service.rs",
    ] {
        let source = manifest.join(relative);
        println!("cargo:rerun-if-changed={}", source.display());
        if let Ok(metadata) = std::fs::metadata(&source) {
            assert!(
                metadata.modified().unwrap() <= built_at,
                "desk-engine is older than {}; rebuild with python -I scripts/build_engine.py",
                source.display()
            );
        }
    }
    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=static=desk_engine");
    println!("cargo:rerun-if-changed={}", library.display());
    if target_os == "macos" {
        let dependencies = lib_dir.join("native-static-libs.txt");
        println!("cargo:rerun-if-changed={}", dependencies.display());
        let flags = std::fs::read_to_string(&dependencies)
            .expect("先运行 build_engine.py 生成 macOS Desk 链接依赖");
        let mut flags = flags.split_whitespace();
        while let Some(flag) = flags.next() {
            if flag == "-framework" {
                let name = flags.next().expect("缺少 framework 名称");
                println!("cargo:rustc-link-lib=framework={name}");
            } else if let Some(name) = flag.strip_prefix("-l") {
                println!("cargo:rustc-link-lib={name}");
            } else {
                panic!("未知 macOS Desk 链接参数：{flag}");
            }
        }
        return;
    }
    if target_os == "linux" {
        const CODECS: &[&str] = &["yuv", "aom", "vpx", "opus", "sodium"];
        const FFMPEG: &[&str] = &[
            "avformat",
            "avcodec",
            "swresample",
            "avutil",
            "x264",
            "x265",
            "z",
        ];
        println!("cargo:rerun-if-env-changed=DESK_STATIC_CODEC_DIR");
        println!("cargo:rerun-if-env-changed=DESK_STATIC_FFMPEG_DIR");
        let static_codecs = std::env::var_os("DESK_STATIC_CODEC_DIR");
        let static_ffmpeg = std::env::var_os("DESK_STATIC_FFMPEG_DIR");
        println!("cargo:rerun-if-env-changed=DESK_STATIC_AOM_DIR");
        println!("cargo:rerun-if-env-changed=DESK_STATIC_YUV_DIR");
        let static_aom = std::env::var_os("DESK_STATIC_AOM_DIR");
        let static_yuv = std::env::var_os("DESK_STATIC_YUV_DIR");
        let static_search =
            std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("static-native");
        if static_ffmpeg.is_some() || static_codecs.is_some() || static_aom.is_some() || static_yuv.is_some() {
            std::fs::create_dir_all(&static_search).expect("Create static archive directory");
            println!("cargo:rustc-link-search=native={}", static_search.display());
        }
        for (dir, libraries) in [(&static_ffmpeg, FFMPEG), (&static_codecs, CODECS), (&static_aom, &["aom"][..]), (&static_yuv, &["yuv"][..])] {
            if let Some(dir) = dir {
                let dir = std::path::Path::new(dir);
                for name in libraries {
                    let archive = dir.join(format!("lib{name}.a"));
                    assert!(
                        archive.is_file(),
                        "Missing static archive: {}",
                        archive.display()
                    );
                    println!("cargo:rerun-if-changed={}", archive.display());
                    // The sysroot can also contain distro archives with the same names.
                    std::fs::copy(&archive, static_search.join(format!("libdesk_adapter_{name}.a")))
                        .expect("Stage selected static archive");
                }
            }
        }
        let link_static = |name: &str| {
            (static_codecs.is_some() && CODECS.contains(&name))
                || (static_ffmpeg.is_some() && FFMPEG.contains(&name))
                || (static_aom.is_some() && name == "aom")
                || (static_yuv.is_some() && name == "yuv")
        };
        let flags = std::process::Command::new("pkg-config")
            .args([
                "--libs",
                "gstreamer-app-1.0",
                "gstreamer-video-1.0",
                "gio-2.0",
                "gtk+-3.0",
                "libudev",
                "libyuv",
                "aom",
                "libsodium",
            ])
            .output()
            .expect("Linux desktop build requires pkg-config");
        assert!(
            flags.status.success(),
            "Linux desktop development libraries unavailable"
        );
        for flag in String::from_utf8(flags.stdout).unwrap().split_whitespace() {
            if let Some(name) = flag.strip_prefix("-l") {
                if link_static(name) {
                    continue;
                }
                println!("cargo:rustc-link-lib={name}");
            } else if let Some(path) = flag.strip_prefix("-L") {
                println!("cargo:rustc-link-search=native={path}");
            }
        }
        // Linux 使用系统多媒体/X11 库，不能传入 Windows 导入库或静态 CRT 参数。
        for name in [
            "avformat",
            "avcodec",
            "swresample",
            "avutil",
            "yuv",
            "vpx",
            "aom",
            "opus",
            "sodium",
            "X11",
            "Xext",
            "Xfixes",
            "Xrandr",
            "Xtst",
            "xkbcommon",
            "xcb",
            "xcb-shm",
            "xcb-randr",
            "xcb-xfixes",
            "drm",
            "gbm",
            "asound",
            "pulse",
            "pulse-simple",
            "dbus-1",
            "udev",
            "stdc++",
            "dl",
            "m",
            "pthread",
        ] {
            if link_static(name) {
                println!("cargo:rustc-link-lib=static=desk_adapter_{name}");
            } else {
                println!("cargo:rustc-link-lib={name}");
            }
        }
        if static_ffmpeg.is_some() {
            for name in ["x264", "x265", "z"] {
                println!("cargo:rustc-link-lib=static=desk_adapter_{name}");
            }
            // Drivers remain provided by the host; FFmpeg's VAAPI glue needs their ABI.
            for name in ["va-drm", "va", "atomic"] {
                println!("cargo:rustc-link-lib={name}");
            }
        }
        return;
    }
    // 引擎用静态 CRT：ffmpeg/libx264/libx265/libmfx 都是 /MT 构建。
    println!("cargo:rerun-if-env-changed=VCPKG_INSTALLED_ROOT");
    if let Ok(vcpkg) = std::env::var("VCPKG_INSTALLED_ROOT") {
        let triplet = match std::env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
            "x86" => "x86-windows-static",
            "x86_64" => "x64-windows-static",
            "aarch64" => "arm64-windows-static",
            arch => panic!("unsupported Windows Desk architecture: {arch}"),
        };
        println!(
            "cargo:rustc-link-search=native={}",
            std::path::Path::new(&vcpkg)
                .join(triplet)
                .join("lib")
                .display()
        );
    }
    for name in [
        "avcodec",
        "avutil",
        "avformat",
        "libx264",
        "x265-static",
        "yuv",
        "vpx",
        "aom",
        "opus",
    ] {
        println!("cargo:rustc-link-lib=static={name}");
    }
    if matches!(
        std::env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str(),
        "x86" | "x86_64"
    ) {
        println!("cargo:rustc-link-lib=static=libmfx");
    }
    // 独立静态库的原生依赖必须在宿主链接时明确提供。
    // 引擎不链接官方 GUI 框架；系统库用于采集/编码/输入/网络及本进程隐私窗口。
    for name in [
        "User32",
        "avrt",
        "shcore",
        "bcrypt",
        "ole32",
        "advapi32",
        "d3d11",
        "dxgi",
        "mfuuid",
        "strmiids",
        "WtsApi32",
        "sas",
        "Newdev",
        "cfgmgr32",
        "comctl32",
        "credui",
        "crypt32",
        "cryptnet",
        "dbghelp",
        "fwpuclnt",
        "gdi32",
        "iphlpapi",
        "msimg32",
        "ncrypt",
        "ntdll",
        "opengl32",
        "pdh",
        "secur32",
        "setupapi",
        "shcore",
        "shell32",
        "shlwapi",
        "synchronization",
        "userenv",
        "winspool",
        "ws2_32",
        "legacy_stdio_definitions",
        "psapi",
        "netapi32",
        "powrprof",
        "oleaut32",
        "uuid",
        "winhttp",
        "winmm",
        "version",
        "wtsapi32",
        // VARIANT 转换（系统属性 API，非窗口系统）。
        "propsys",
    ] {
        println!("cargo:rustc-link-lib={name}");
    }
    println!("cargo:rerun-if-changed={}", library.display());
}
