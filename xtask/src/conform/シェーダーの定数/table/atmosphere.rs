//! @coupled @purpose 大気の数学の正本と、そのシェーダー側のコピーの対応。触れるのは大気の積分と写像に属する定数だけである。
//! 太陽相対フレームのコピーがここに在るのは、その正本が大気の方位の規約(スカイビューの参照)と同じ値だからである。

use super::定数の組;

pub(super) const 定数一覧: [定数の組; 6] = [
    定数の組 {
        正本パス: "crates/blitz_render/src/atmosphere/integration/太陽の見え方.rs",
        正本の前置き: "pub(in crate::atmosphere) const 遮蔽球を縮める半径メートル: f64 = ",
        コピーのパス: "shaders/atmosphere_scatter.slang",
        コピーの前置き: "static const float shadowSphereShrinkMeters = ",
    },
    定数の組 {
        正本パス: "crates/blitz_render/src/atmosphere/mapping/skyview_lookup.rs",
        正本の前置き: "pub(in crate::atmosphere) const 方位を決められない水平成分の長さ: f64 = ",
        コピーのパス: "shaders/skyview_ray_lookup.slang",
        コピーの前置き: "static const float skyAzimuthEpsilon = ",
    },
    定数の組 {
        正本パス: "crates/blitz_render/src/atmosphere/mapping/skyview_lookup.rs",
        正本の前置き: "pub(in crate::atmosphere) const 方位を決められない水平成分の長さ: f64 = ",
        コピーのパス: "shaders/sun_relative_frame.slang",
        コピーの前置き: "static const float sunRelativeAzimuthEpsilon = ",
    },
    定数の組 {
        正本パス: "crates/blitz_render/src/atmosphere/integration/多重散乱の等比級数.rs",
        正本の前置き: "pub(in crate::atmosphere) const 公比の上限: f64 = ",
        コピーのパス: "shaders/atmosphere_multiscatter.slang",
        コピーの前置き: "static const float multiScatterRatioLimit = ",
    },
    定数の組 {
        正本パス: "crates/blitz_render/src/atmosphere/integration/skyview_march.rs",
        正本の前置き: "pub(in crate::atmosphere) const 標本区間数: u32 = ",
        コピーのパス: "shaders/atmosphere_skyview_march.slang",
        コピーの前置き: "static const uint skyViewStepCount = ",
    },
    定数の組 {
        正本パス: "crates/blitz_render/src/atmosphere/integration/aerial_march.rs",
        正本の前置き: "pub(in crate::atmosphere) const スライスあたりの標本区間数: u32 = ",
        コピーのパス: "shaders/atmosphere_aerial_march.slang",
        コピーの前置き: "static const uint aerialSegmentsPerSlice = ",
    },
];
