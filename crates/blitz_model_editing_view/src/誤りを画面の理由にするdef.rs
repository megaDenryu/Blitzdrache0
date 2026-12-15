//! 誤りを画面の理由にする: `blitz_model_editing_view`(層5)が依存する下のクレートの誤りの型を、画面の理由(`画面の理由`)へ変える読み替えのトレイト。
//!
//! 孤児の規則により、`blitz_editor_view` の `画面に出す理由` は、そのクレートから見て外のクレートの型へ実装できない。そのため、型が見える最も低い画面の層であるこのクレートが、`blitz_prefab_editing_core`・`blitz_model_editing_core`・`blitz_game_catalog`・`blitz_scene_conversion` の誤りの型ごとの理由の文と次にすることを、クレートごとのファイルに置く。呼び出す所は `&失敗.to画面の理由()` の形で渡す。
//! `blitz_editor` にも同じ名前の読み替えのトレイトがあるが、実装する型が重ならないので、1つの呼び出す所で両方を取り込んでも曖昧にならない。
//! 参照: `_doc/設計/画面の文を誤りとログの文から分ける実装の設計.md` の判断4。

#[path = "誤りを画面の理由にするdef/blitz_prefab_editing_core.rs"]
mod blitz_prefab_editing_core;
#[path = "誤りを画面の理由にするdef/blitz_model_editing_core.rs"]
mod blitz_model_editing_core;
#[path = "誤りを画面の理由にするdef/blitz_game_catalog.rs"]
mod blitz_game_catalog;
#[path = "誤りを画面の理由にするdef/blitz_scene_conversion.rs"]
mod blitz_scene_conversion;

use blitz_editor_view::{画面の文, 画面の理由};

/// 誤りを画面の理由にするとは、下のクレートの誤りの型が、利用者へ見せる理由の文と次にすることと詳しい内容を持つ画面の理由へ変わる性質のことである。
pub trait 誤りを画面の理由にする {
    /// この誤りを、画面の理由へ変える。詳しい内容にはこの誤りの `Display` の文が入る。
    fn to画面の理由(&self) -> 画面の理由;
}

/// 利用者が取り除ける断りの理由と次にすることと詳しい内容から、画面の理由を作る。
fn 断り(理由の文: &'static str, 次にすること: &'static str, 詳しい内容: String) -> 画面の理由 {
    画面の理由::new(画面の文::from定数(理由の文)).with次にすること(画面の文::from定数(次にすること)).with詳しい内容(詳しい内容)
}
