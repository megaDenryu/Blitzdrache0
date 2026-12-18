//! @coupled @explain シーン描画の画素段が読む正本と、そのシェーダー側のコピーの対応。触れるのは画素の診断の目盛りと、
//! 材質テクスチャ表の要素数だけである。どちらもシーンの画素段の宣言と直に対応する。

use super::定数の組;

pub(super) const 定数一覧: [定数の組; 3] = [
    定数の組 {
        正本パス: "crates/blitz_render/src/cascade/diagnostic.rs",
        正本の前置き: "const 距離区分の可視化の番号: f32 = ",
        コピーのパス: "shaders/pixel_diagnostic.slang",
        コピーの前置き: "static const float pixelDiagnosticCascadeBands = ",
    },
    定数の組 {
        正本パス: "crates/blitz_render/src/cascade/diagnostic.rs",
        正本の前置き: "const 影可視度の診断の番号: f32 = ",
        コピーのパス: "shaders/pixel_diagnostic.slang",
        コピーの前置き: "static const float pixelDiagnosticShadowVisibility = ",
    },
    定数の組 {
        正本パス: "crates/blitz_render/src/vulkan/材質資源表/capacity.rs",
        正本の前置き: "pub(in crate::vulkan::材質資源表) const 表の要素数: u32 = ",
        コピーのパス: "shaders/scene_surface.slang",
        コピーの前置き: "static const uint materialTextureTableCapacity = ",
    },
];
