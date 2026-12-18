//! @coupled @purpose クラスタ多光源のCPU正本と、そのシェーダー側のコピーの対応。触れるのは、セル1つが指せる光の件数の上限、
//! セルの錐台と直方体を広げる2つの余裕、放射の分母へ足す微小量、光種の生値、映し方の2つの番号だけである。
//! 光種の生値は、CPUがレコードへ書く番号とGPUが点光と判定する番号であり、ずれると光が1つも当たらなくなる。
//!
//! GPU時間の直近の標本数も同じ台帳が持つ。検収の共通語彙(`acceptance`の直近の標本がそろった分布の中央値)がこの数をコピーで持ち、直近の標本が満ちたことを確かめてから
//! p50を読む。正本が動いてコピーが動かないと、満ちていない直近の標本のp50を「直近60フレームの中央値」として読むことになる。
//!
//! 上限件数と余裕と微小量は、値がずれても絵は出てしまう。件数の上限がずれれば添字列の区間の頭が別のセルの区間を指し、
//! 余裕がずれれば境界のセルで光が抜け、微小量がずれれば光の芯の明るさが変わる。どれも実行しても
//! 例外にならないため、ここが機械的に見る。
//!
//! 映し方の番号は、blitz_render が映し方をシェーダーの番号へ変える関数`シェーダーへ渡す映し方の番号`と、照明問い合わせのヘッダを読む`cluster_mapping.slang`の
//! コピーで突き合わせる。ずれると、平行投影の視点のセルを透視投影の対数の刻みで引く食い違いが絵にだけ出る。

use super::定数の組;

const 上限件数の正本: &str = "crates/blitz_render/src/ライティング入力def/局所光源列def.rs";
const 余裕の正本: &str = "crates/blitz_render/src/クラスタ多光源/セルの境界の余白.rs";
const 微小量の正本: &str = "crates/blitz_render/src/クラスタ多光源/点光源の放射def.rs";
const 映し方の番号の正本: &str = "crates/blitz_render/src/vulkan/シェーダーへ渡す映し方の番号def.rs";

pub(super) const 定数一覧: [定数の組; 8] = [
    定数の組 {
        正本パス: "crates/blitz_render/src/vulkan/照明問い合わせ資源/局所光のバイト列.rs",
        正本の前置き: "const 点光の種別: u32 = ",
        コピーのパス: "shaders/local_light_records.slang",
        コピーの前置き: "static const uint localLightKindPoint = ",
    },
    定数の組 {
        正本パス: "crates/blitz_render/src/パス時間の分布.rs",
        正本の前置き: "pub const 直近の標本数: usize = ",
        コピーのパス: "xtask/src/acceptance/直近の標本がそろった分布の中央値.rs",
        コピーの前置き: "const 直近の標本数: usize = ",
    },
    定数の組 {
        正本パス: 上限件数の正本,
        正本の前置き: "const 局所光源の上限件数: usize = ",
        コピーのパス: "shaders/cluster_light_assignment.slang",
        コピーの前置き: "static const uint clusterLightsPerCellCapacity = ",
    },
    定数の組 {
        正本パス: 余裕の正本,
        正本の前置き: "pub const セルの奥行きを広げる相対量: f32 = ",
        コピーのパス: "shaders/cluster_cell_frustum.slang",
        コピーの前置き: "static const float clusterDepthMarginRatio = ",
    },
    定数の組 {
        正本パス: 余裕の正本,
        正本の前置き: "pub const セルの横と縦を広げる画素数: f32 = ",
        コピーのパス: "shaders/cluster_cell_frustum.slang",
        コピーの前置き: "static const float clusterTileMarginPixels = ",
    },
    定数の組 {
        正本パス: 微小量の正本,
        正本の前置き: "pub(crate) const 距離の二乗へ足す微小量: f32 = ",
        コピーのパス: "shaders/local_light_shading.slang",
        コピーの前置き: "static const float localLightSquaredDistanceEpsilon = ",
    },
    定数の組 {
        正本パス: 映し方の番号の正本,
        正本の前置き: "const 透視投影のシェーダーの番号: u32 = ",
        コピーのパス: "shaders/cluster_mapping.slang",
        コピーの前置き: "static const uint clusterPerspectiveProjection = ",
    },
    定数の組 {
        正本パス: 映し方の番号の正本,
        正本の前置き: "const 平行投影のシェーダーの番号: u32 = ",
        コピーのパス: "shaders/cluster_mapping.slang",
        コピーの前置き: "static const uint clusterOrthographicProjection = ",
    },
];
