//! @explain @contract XPBDの並列方式の計測のセット(set0)の束縛番号の正本と、その番号を宣言するシェーダーの対応。
//! 正本は計測のディスクリプタ1ファイルであり、写しは工程ごとのシェーダー4ファイルに分かれる。
//! 同じ束縛を複数のファイルが宣言するものは、最初に宣言するファイル1つを写しとして突き合わせる。

use super::束縛番号の組;

const 正本: &str = "crates/blitz_render/src/vulkan/xpbd計測の資源/descriptor.rs";
const 共通の工程: &str = "shaders/xpbd_step.slang";
const 原子加算: &str = "shaders/xpbd_atomic.slang";
const 二段階: &str = "shaders/xpbd_two_stage.slang";

pub(super) const 束縛番号の組の一覧: [束縛番号の組; 9] = [
    束縛番号の組 {
        正本パス: 正本,
        正本の前置き: "pub(crate) const 定数の束縛番号: 束縛番号 = 束縛番号::new",
        コピーのパス: 共通の工程,
        コピーの変数名: "params",
        セット番号: 0,
    },
    束縛番号の組 {
        正本パス: 正本,
        正本の前置き: "pub(crate) const 点の束縛番号: 束縛番号 = 束縛番号::new",
        コピーのパス: 共通の工程,
        コピーの変数名: "points",
        セット番号: 0,
    },
    束縛番号の組 {
        正本パス: 正本,
        正本の前置き: "pub(crate) const 前の位置の束縛番号: 束縛番号 = 束縛番号::new",
        コピーのパス: 共通の工程,
        コピーの変数名: "previousPositions",
        セット番号: 0,
    },
    束縛番号の組 {
        正本パス: 正本,
        正本の前置き: "pub(crate) const 拘束の引数の束縛番号: 束縛番号 = 束縛番号::new",
        コピーのパス: 原子加算,
        コピーの変数名: "constraints",
        セット番号: 0,
    },
    束縛番号の組 {
        正本パス: 正本,
        正本の前置き: "pub(crate) const ラグランジュ乗数の束縛番号: 束縛番号 = 束縛番号::new",
        コピーのパス: 共通の工程,
        コピーの変数名: "lambdas",
        セット番号: 0,
    },
    束縛番号の組 {
        正本パス: 正本,
        正本の前置き: "pub(crate) const 補正の累積の束縛番号: 束縛番号 = 束縛番号::new",
        コピーのパス: 原子加算,
        コピーの変数名: "correctionAccumulators",
        セット番号: 0,
    },
    束縛番号の組 {
        正本パス: 正本,
        正本の前置き: "pub(crate) const 補正の候補の束縛番号: 束縛番号 = 束縛番号::new",
        コピーのパス: 二段階,
        コピーの変数名: "correctionCandidates",
        セット番号: 0,
    },
    束縛番号の組 {
        正本パス: 正本,
        正本の前置き: "pub(crate) const 隣接の区間の束縛番号: 束縛番号 = 束縛番号::new",
        コピーのパス: 原子加算,
        コピーの変数名: "adjacencyOffsets",
        セット番号: 0,
    },
    束縛番号の組 {
        正本パス: 正本,
        正本の前置き: "pub(crate) const 隣接の項目の束縛番号: 束縛番号 = 束縛番号::new",
        コピーのパス: 二段階,
        コピーの変数名: "adjacencyEntries",
        セット番号: 0,
    },
];
