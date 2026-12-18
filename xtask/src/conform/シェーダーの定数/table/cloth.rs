//! @coupled @purpose @rejected 布シミュレーションの正本と、そのコピーの対応。計算の発行が刻む班のスレッド数を、拘束の工程のシェーダーの
//! `threadsPerGroup`と突き合わせる。値がずれると色の区間の端の拘束が処理されないまま絵も報告も出るため、ここが機械的に見る。
//! 拘束1件のバイト数と目標拘束1件のバイト数と目標位置1件のバイト数と曲げ拘束1件のバイト数と粒子1件のバイト数は、書き手(`blitz_sim::gpu_layout`)と、
//! blitz_simへ依存できないため値を持ち直した読み手(`blitz_render::cloth_material`)を突き合わせる。ずれると内容の検証が別の位置を読み、検証が通ったまま絵が壊れる。
//! XPBDの退化の下限3つ(距離拘束の2点の距離・面の曲げ拘束の共有する辺の長さ・三角形の面積ベクトルの長さ)は、CPU正本(`blitz_sim::xpbd`)とGPUのコピー
//! (`shaders/xpbd_projection.slang`・`shaders/xpbd_bending_projection.slang`)を突き合わせる。ずれると同じ形を片側だけ退化として扱う。突き合わせはどちらも同じ次元の裸の数で行う。
//! CPU正本は単位の型の定数の材料として裸の数の定数を名前付きで置き、GPUのコピーは距離と辺を長さの2乗でなく長さで比べる形に揃えた(2乗の表記1e-12と長さの表記1e-6を検査が読み替える形は採らない)。

use super::定数の組;

pub(super) const 定数一覧: [定数の組; 10] = [
    定数の組 {
        正本パス: "crates/blitz_render/src/vulkan/frame/record/布のパス/dispatch.rs",
        正本の前置き: "const 班のスレッド数: u32 = ",
        コピーのパス: "shaders/cloth_constraint.slang",
        コピーの前置き: "static const uint threadsPerGroup = ",
    },
    定数の組 {
        正本パス: "crates/blitz_sim/src/gpuレイアウト/xpbd.rs",
        正本の前置き: "pub const 拘束1件のバイト数: usize = ",
        コピーのパス: "crates/blitz_render/src/布素材def/coloring.rs",
        コピーの前置き: "pub(super) const 拘束1件のバイト数: usize = ",
    },
    定数の組 {
        正本パス: "crates/blitz_sim/src/gpuレイアウト/xpbd/target.rs",
        正本の前置き: "pub const 目標拘束1件のバイト数: usize = ",
        コピーのパス: "crates/blitz_render/src/布素材def/目標拘束の確認.rs",
        コピーの前置き: "pub(super) const 目標拘束1件のバイト数: usize = ",
    },
    定数の組 {
        正本パス: "crates/blitz_sim/src/gpuレイアウト/xpbd/target.rs",
        正本の前置き: "pub const 目標位置1件のバイト数: usize = ",
        コピーのパス: "crates/blitz_render/src/布素材def/目標拘束の確認.rs",
        コピーの前置き: "pub(super) const 目標位置1件のバイト数: usize = ",
    },
    定数の組 {
        正本パス: "crates/blitz_render/src/vulkan/frame/record/布のパス/dispatch.rs",
        正本の前置き: "const 班のスレッド数: u32 = ",
        コピーのパス: "shaders/cloth_bending.slang",
        コピーの前置き: "static const uint threadsPerGroup = ",
    },
    定数の組 {
        正本パス: "crates/blitz_sim/src/gpuレイアウト/xpbd/bending.rs",
        正本の前置き: "pub const 曲げ拘束1件のバイト数: usize = ",
        コピーのパス: "crates/blitz_render/src/布素材def/布素材の曲げ拘束def/曲げ拘束の確認.rs",
        コピーの前置き: "pub(super) const 曲げ拘束1件のバイト数: usize = ",
    },
    定数の組 {
        正本パス: "crates/blitz_sim/src/gpuレイアウト/粒子のバイト列.rs",
        正本の前置き: "const 粒子1件のバイト数: usize = ",
        コピーのパス: "crates/blitz_render/src/布素材def/布素材の粒子def/逆質量の確認.rs",
        コピーの前置き: "pub(super) const 粒子1件のバイト数: usize = ",
    },
    定数の組 {
        正本パス: "crates/blitz_sim/src/xpbd/距離の正典の射影.rs",
        正本の前置き: "const 向きが定まる最小の距離のメートル: f32 = ",
        コピーのパス: "shaders/xpbd_projection.slang",
        コピーの前置き: "static const float minimumDistance = ",
    },
    定数の組 {
        正本パス: "crates/blitz_sim/src/xpbd/距離の正典の射影.rs",
        正本の前置き: "const 向きが定まる最小の距離のメートル: f32 = ",
        コピーのパス: "shaders/xpbd_bending_projection.slang",
        コピーの前置き: "static const float minimumEdgeLength = ",
    },
    定数の組 {
        正本パス: "crates/blitz_sim/src/xpbd/曲げの面の射影.rs",
        正本の前置き: "const 面が定まる最小の面積の平方メートル: f32 = ",
        コピーのパス: "shaders/xpbd_bending_projection.slang",
        コピーの前置き: "static const float minimumAreaVectorLength = ",
    },
];
