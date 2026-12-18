//! @explain @contract 布シミュレーションの統一セット(set0)の束縛番号の正本と、その番号を宣言するシェーダーの対応。
//! 正本は布のディスクリプタ1ファイルであり、写しは工程ごとのシェーダーに分かれる。
//! 同じ束縛を複数のファイルが宣言するものは、最初に宣言するファイル1つを写しとして突き合わせる。

use super::束縛番号の組;

const 正本: &str = "crates/blitz_render/src/vulkan/cloth/descriptor.rs";
const 介入と積分: &str = "shaders/cloth_step.slang";
const 拘束: &str = "shaders/cloth_constraint.slang";
const 空間ハッシュ: &str = "shaders/cloth_hash.slang";
const 目標拘束: &str = "shaders/cloth_target.slang";
const 曲げ拘束: &str = "shaders/cloth_bending.slang";

const fn 束縛番号の組を組み立てる(前置き: &'static str, コピーのパス: &'static str, コピーの変数名: &'static str) -> 束縛番号の組 {
    束縛番号の組 {
        正本パス: 正本,
        正本の前置き: 前置き,
        コピーのパス,
        コピーの変数名,
        セット番号: 0,
    }
}

pub(super) const 束縛番号の組の一覧: [束縛番号の組; 14] = [
    束縛番号の組を組み立てる("pub(crate) const 定数の束縛番号: 束縛番号 = 束縛番号::new", 介入と積分, "params"),
    束縛番号の組を組み立てる("pub(crate) const 粒子の束縛番号: 束縛番号 = 束縛番号::new", 介入と積分, "particles"),
    束縛番号の組を組み立てる("pub(crate) const 前位置の束縛番号: 束縛番号 = 束縛番号::new", 介入と積分, "previousPositions"),
    束縛番号の組を組み立てる("pub(crate) const 介入の束縛番号: 束縛番号 = 束縛番号::new", 介入と積分, "interventions"),
    束縛番号の組を組み立てる("pub(crate) const 拘束の引数の束縛番号: 束縛番号 = 束縛番号::new", 拘束, "constraints"),
    束縛番号の組を組み立てる("pub(crate) const セルカウントの束縛番号: 束縛番号 = 束縛番号::new", 空間ハッシュ, "cellCounts"),
    束縛番号の組を組み立てる("pub(crate) const セル格納の束縛番号: 束縛番号 = 束縛番号::new", 空間ハッシュ, "cellSlots"),
    束縛番号の組を組み立てる("pub(crate) const 布頂点の束縛番号: 束縛番号 = 束縛番号::new", "shaders/cloth_vertex.slang", "clothVertices"),
    束縛番号の組を組み立てる("pub(crate) const スキン済み頂点の束縛番号: 束縛番号 = 束縛番号::new", 目標拘束, "skinnedVertices"),
    束縛番号の組を組み立てる("pub(crate) const 目標の更新対応の束縛番号: 束縛番号 = 束縛番号::new", 目標拘束, "targetUpdatePairs"),
    束縛番号の組を組み立てる("pub(crate) const ラグランジュ乗数の束縛番号: 束縛番号 = 束縛番号::new", 拘束, "lambdas"),
    束縛番号の組を組み立てる("pub(crate) const 目標拘束の引数の束縛番号: 束縛番号 = 束縛番号::new", 目標拘束, "targetParams"),
    束縛番号の組を組み立てる("pub(crate) const 目標位置の束縛番号: 束縛番号 = 束縛番号::new", 目標拘束, "targets"),
    束縛番号の組を組み立てる("pub(crate) const 曲げ拘束の引数の束縛番号: 束縛番号 = 束縛番号::new", 曲げ拘束, "bendingConstraints"),
];
