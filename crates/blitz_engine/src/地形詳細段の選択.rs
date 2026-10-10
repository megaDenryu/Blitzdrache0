//! 地形LODの選択。毎フレーム、常駐しているチャンクごとにどの詳細段を描くかを決める。
//! 段の語彙と幾何はレンダラーとアセットが持ち、この層は「どれを描くか」の判断だけを持つ。判断はファイルにもGPUにも触れず、
//! 常駐していないチャンクを要求しない。
//! 参照: `_doc/設計/地形とカメラ相対描画.md`「LOD」

#[path = "地形詳細段の選択/distance.rs"]
mod distance;
#[path = "地形詳細段の選択/error.rs"]
mod error;
#[path = "地形詳細段の選択/hysteresis.rs"]
mod hysteresis;
#[path = "地形詳細段の選択/relaxation.rs"]
mod relaxation;
#[cfg(test)]
#[path = "地形詳細段の選択/緩和tests.rs"]
mod 緩和tests;
#[path = "地形詳細段の選択/地形詳細段の選択設定.rs"]
mod 地形詳細段の選択設定;
#[path = "地形詳細段の選択/selector.rs"]
mod selector;

pub use error::地形LOD選択の生成Error;
pub use 地形詳細段の選択設定::地形LOD選択設定;
pub use selector::地形LOD選択器;
