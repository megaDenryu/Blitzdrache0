//! @coupled @explain 遠方環境の派生表現を焼く側と消費する側の正本、およびそのシェーダー側のコピーの対応。
//! 触れるのは拡散照度・鏡面畳込み・反射率積分表の標本数と、標準の物理ベース描画が間接光へ使う基準反射率だけである。

use super::定数の組;

pub(super) const 定数一覧: [定数の組; 4] = [
    定数の組 {
        正本パス: "crates/blitz_render/src/遠方環境/derived/拡散照度.rs",
        正本の前置き: "pub const 拡散照度の標本数: u32 = ",
        コピーのパス: "shaders/diffuse_irradiance.slang",
        コピーの前置き: "static const uint diffuseIrradianceSampleCount = ",
    },
    定数の組 {
        正本パス: "crates/blitz_render/src/遠方環境/derived/鏡面畳込み.rs",
        正本の前置き: "pub const 鏡面畳込みの標本数: u32 = ",
        コピーのパス: "shaders/specular_prefilter.slang",
        コピーの前置き: "static const uint specularPrefilterSampleCount = ",
    },
    定数の組 {
        正本パス: "crates/blitz_render/src/遠方環境/derived/brdf_integration.rs",
        正本の前置き: "pub const 反射率積分表の標本数: u32 = ",
        コピーのパス: "shaders/brdf_integration.slang",
        コピーの前置き: "static const uint brdfIntegrationSampleCount = ",
    },
    定数の組 {
        正本パス: "crates/blitz_render/src/遠方環境/consume/fresnel.rs",
        正本の前置き: "pub const 誘電体の基準反射率: f64 = ",
        コピーのパス: "shaders/distant_environment_shading.slang",
        コピーの前置き: "static const float dielectricBaseReflectance = ",
    },
];
