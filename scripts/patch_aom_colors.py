"""Signal the BT.601 limited-range matrix used by scrap's libyuv conversion."""
from pathlib import Path


def patch(tree: Path) -> None:
    path = tree / 'libs/scrap/src/common/aom.rs'
    original = path.read_text(encoding='utf-8')
    anchor = '        call_ctl!(ctx, AOME_SET_CPUUSED, get_cpu_speed(cfg.g_w, cfg.g_h));'
    previous = '''        // ARGBToI420/ARGBToI444 use libyuv's BT.601 limited-range matrix.
        // Signal it in AV1 rather than letting HD decoders infer BT.709.
        // H.273 matrix_coefficients 6 = SMPTE 170M / BT.601.
        const LIBYUV_MATRIX_COEFFICIENTS: i32 = 6;
        call_aom!(aom_codec_control(ctx, AV1E_SET_MATRIX_COEFFICIENTS as i32, LIBYUV_MATRIX_COEFFICIENTS));
        call_aom!(aom_codec_control(ctx, AV1E_SET_COLOR_RANGE as i32, 0i32));
''' + anchor
    replacement = '''        // Eight-bit desktop RGB is sRGB; libyuv uses BT.601 limited-range YUV.
        // Signal the complete triplet so decoders do not substitute BT.709 YUV.
        call_aom!(aom_codec_control(ctx, AV1E_SET_COLOR_PRIMARIES as i32, aom_color_primaries::AOM_CICP_CP_BT_709 as i32));
        call_aom!(aom_codec_control(ctx, AV1E_SET_TRANSFER_CHARACTERISTICS as i32, aom_transfer_characteristics::AOM_CICP_TC_SRGB as i32));
        call_aom!(aom_codec_control(ctx, AV1E_SET_MATRIX_COEFFICIENTS as i32, aom_matrix_coefficients::AOM_CICP_MC_BT_601 as i32));
        call_aom!(aom_codec_control(ctx, AV1E_SET_COLOR_RANGE as i32, aom_color_range::AOM_CR_STUDIO_RANGE as i32));
''' + anchor
    if replacement in original:
        return
    original = original.replace(previous, anchor, 1)
    if original.count(anchor) != 1:
        raise RuntimeError('Review pinned AOM color adapter')
    path.write_bytes(original.replace(anchor, replacement, 1).encode('utf-8'))
