//! @explain @purpose @see 地形の詳細段の語彙。詳細段そのものと、束ごとにどの詳細段を描くかの選択の2つを持つ。
//! 詳細段の選択が詳細段の定義と離れると、番号の意味が2箇所で決まるため同じ木の下へ置く。
//! 参照: `_doc/設計/地形とカメラ相対描画.md`「LOD」

#[path = "地形の詳細段/level.rs"]
mod level;
#[path = "地形の詳細段/selection.rs"]
mod selection;

pub use level::地形詳細段;
pub use selection::地形詳細段選択;
pub(crate) use selection::詳細段を参照する;
