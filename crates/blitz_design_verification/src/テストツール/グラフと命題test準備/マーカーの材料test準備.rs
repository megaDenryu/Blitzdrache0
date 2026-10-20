//! 設計解釈マーカーだけを宣言したグラフと、マーカーの宣言を組む関数。マーカーの問いの回帰テストの見本が、同じグラフを見る。判定は持たない。

use std::path::PathBuf;

use super::型の参照;
use crate::{マーカーの実装, 上位トレイトの宣言, 宣言の出どころ, 設計概念の識別用情報, 設計概念ノード, 設計解釈マーカーの宣言の一覧, 設計関係グラフ};

/// 設計解釈マーカーのトレイトの参照。付いているマーカーのトレイトは正本のモジュールパスに置く。
pub(crate) fn マーカーの参照(名前: &str) -> 設計概念の識別用情報 {
    設計概念の識別用情報::fromトレイトのモジュールパスと名前("blitz_design::marker", 名前)
}

fn マーカーの出どころ() -> 宣言の出どころ {
    宣言の出どころ::new(PathBuf::from("crates/blitz_design/src/marker.rs"), 1)
}

/// 下のマーカーが上のマーカーを上位トレイトとして宣言する1件。
pub(crate) fn マーカーの上位(下: &str, 上: &str) -> 上位トレイトの宣言 {
    上位トレイトの宣言::new(マーカーの参照(下), マーカーの参照(上), マーカーの出どころ())
}

/// 型が、名前のマーカーを実装する1件。
pub(crate) fn マーカーの実装を組む(型の名前: &str, マーカー: &str) -> マーカーの実装 {
    マーカーの実装::new(型の参照(型の名前), マーカーの参照(マーカー), マーカーの出どころ())
}

/// `trait M不変Entity: MEntity` と `trait MModelState: M不変Data` を持ち、`旅行者の現在地` が `MModelState` だけを実装するグラフ。エッジは1本も無い。
pub(crate) fn マーカーだけが付いているグラフ() -> 設計関係グラフ {
    let mut 概念一覧: Vec<設計概念ノード> = ["MEntity", "M不変Entity", "MModelState", "M不変Data"]
        .map(|名前| 設計概念ノード::fromトレイトのモジュールパスと名前("blitz_design::marker", 名前))
        .to_vec();
    概念一覧.push(設計概念ノード::from型のモジュールパスと名前("blitz_esca::traveler", "旅行者の現在地"));
    let 宣言 = 設計解釈マーカーの宣言の一覧::new(
        ["MEntity", "M不変Entity", "MModelState", "M不変Data"].map(マーカーの参照).to_vec(),
        vec![マーカーの実装を組む("旅行者の現在地", "MModelState")],
        vec![マーカーの上位("M不変Entity", "MEntity"), マーカーの上位("MModelState", "M不変Data")],
    );
    設計関係グラフ::組み立てる(概念一覧, Vec::new(), Vec::new(), 宣言).グラフを取り出す()
}
