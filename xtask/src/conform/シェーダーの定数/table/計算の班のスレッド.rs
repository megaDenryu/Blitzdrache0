//! @coupled @purpose 計算の発行が刻む1班の一辺と、シェーダーが`numthreads`へ書くスレッド数の対応。
//! 領域をまたいで1つの台帳にするのは、これがどの計算パスにも同じ形で現れる1つの合意だからである。
//! 値がずれると端のテクセルが焼かれないか二重に焼かれるが、絵はそれらしく出るため走らせても気付けない。

use super::定数の組;

const 大気の一辺の正本: &str = "crates/blitz_render/src/vulkan/大気のベイク済み画像の資源/inputs/計算の班数.rs";
const 平面の一辺: &str = "const 平面の計算の班の一辺: u32 = ";
const 派生表現の一辺の正本: &str = "crates/blitz_render/src/vulkan/派生表現の資源/inputs.rs";
const 局所可視性の一辺の正本: &str = "crates/blitz_render/src/vulkan/frame/record/局所可視性のパス.rs";
const スレッド数のコピーの前置き: &str = "static const uint threadsPerSide = ";

pub(super) const 定数一覧: [定数の組; 12] = [
    定数の組 {
        正本パス: 大気の一辺の正本,
        正本の前置き: 平面の一辺,
        コピーのパス: "shaders/atmosphere_transmittance.slang",
        コピーの前置き: スレッド数のコピーの前置き,
    },
    定数の組 {
        正本パス: 大気の一辺の正本,
        正本の前置き: 平面の一辺,
        コピーのパス: "shaders/atmosphere_multiscatter.slang",
        コピーの前置き: スレッド数のコピーの前置き,
    },
    定数の組 {
        正本パス: 大気の一辺の正本,
        正本の前置き: 平面の一辺,
        コピーのパス: "shaders/atmosphere_skyview.slang",
        コピーの前置き: スレッド数のコピーの前置き,
    },
    定数の組 {
        正本パス: 大気の一辺の正本,
        正本の前置き: "const 立体の計算の班の一辺: u32 = ",
        コピーのパス: "shaders/atmosphere_aerial.slang",
        コピーの前置き: スレッド数のコピーの前置き,
    },
    定数の組 {
        正本パス: "crates/blitz_render/src/vulkan/frame/record/自動露出のパス.rs",
        正本の前置き: "const 集計の班の一辺: u32 = ",
        コピーのパス: "shaders/auto_exposure_histogram.slang",
        コピーの前置き: スレッド数のコピーの前置き,
    },
    定数の組 {
        正本パス: "crates/blitz_render/src/vulkan/クラスタ選別の資源.rs",
        正本の前置き: "const 班1つが受け持つセル数: u32 = ",
        コピーのパス: "shaders/cluster_light_assignment.slang",
        コピーの前置き: "static const uint clusterAssignmentThreadsPerGroup = ",
    },
    定数の組 {
        正本パス: 派生表現の一辺の正本,
        正本の前置き: "const 計算の班の一辺: u32 = ",
        コピーのパス: "shaders/diffuse_irradiance.slang",
        コピーの前置き: スレッド数のコピーの前置き,
    },
    定数の組 {
        正本パス: 派生表現の一辺の正本,
        正本の前置き: "const 計算の班の一辺: u32 = ",
        コピーのパス: "shaders/specular_prefilter.slang",
        コピーの前置き: スレッド数のコピーの前置き,
    },
    定数の組 {
        正本パス: 派生表現の一辺の正本,
        正本の前置き: "const 計算の班の一辺: u32 = ",
        コピーのパス: "shaders/brdf_integration.slang",
        コピーの前置き: スレッド数のコピーの前置き,
    },
    定数の組 {
        正本パス: "crates/blitz_render/src/vulkan/遠方環境の資源/inputs.rs",
        正本の前置き: "const 計算の班の一辺: u32 = ",
        コピーのパス: "shaders/distant_environment.slang",
        コピーの前置き: スレッド数のコピーの前置き,
    },
    定数の組 {
        正本パス: 局所可視性の一辺の正本,
        正本の前置き: "const 班の一辺: u32 = ",
        コピーのパス: "shaders/local_visibility_occlusion.slang",
        コピーの前置き: スレッド数のコピーの前置き,
    },
    定数の組 {
        正本パス: 局所可視性の一辺の正本,
        正本の前置き: "const 班の一辺: u32 = ",
        コピーのパス: "shaders/local_visibility_blur.slang",
        コピーの前置き: スレッド数のコピーの前置き,
    },
];
