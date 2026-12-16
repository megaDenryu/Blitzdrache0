//! 誤りを画面の理由にする: `blitz_editor`(層6)から見て外のクレートの誤りの型を、画面の理由(`画面の理由`)へ変える読み替えのトレイト。
//!
//! 孤児の規則により、`blitz_editor_view` の `画面に出す理由` は、そのクレートから見て外のクレートの型へ実装できない。そのため、型が見える最も低い画面の層であるこのクレートが、外のクレートの誤りの型ごとの理由の文と次にすることを、クレートごとのファイルに置く。呼び出す所は `&失敗.to画面の理由()` の形で渡す。
//! `blitz_model_editing_view` にも同じ名前の読み替えのトレイトがあるが、実装する型が重ならないので、1つの呼び出す所で両方を取り込んでも曖昧にならない。
//! 参照: `_doc/設計/画面の文を誤りとログの文から分ける実装の設計.md` の判断4。

#[path = "誤りを画面の理由にするdef/blitz_chunk_editing_core.rs"]
mod blitz_chunk_editing_core;
#[path = "誤りを画面の理由にするdef/blitz_chunk_editing_view.rs"]
mod blitz_chunk_editing_view;
#[path = "誤りを画面の理由にするdef/blitz_editor_gateway.rs"]
mod blitz_editor_gateway;
#[path = "誤りを画面の理由にするdef/blitz_editor_web_core.rs"]
mod blitz_editor_web_core;
#[path = "誤りを画面の理由にするdef/blitz_form_version_json.rs"]
mod blitz_form_version_json;
#[cfg(feature = "試遊")]
#[path = "誤りを画面の理由にするdef/blitz_game_dll_loader.rs"]
mod blitz_game_dll_loader;
#[cfg(feature = "試遊")]
#[path = "誤りを画面の理由にするdef/blitz_running_world.rs"]
mod blitz_running_world;
#[path = "誤りを画面の理由にするdef/プロジェクトの操作.rs"]
mod プロジェクトの操作;
#[path = "誤りを画面の理由にするdef/標準.rs"]
mod 標準;
#[path = "誤りを画面の理由にするdef/編集できるファイルの確認の読み替え.rs"]
mod 編集できるファイルの確認の読み替え;

use blitz_editor_view::画面の理由;

/// 誤りを画面の理由にするとは、外のクレートの誤りの型が、利用者へ見せる理由の文と次にすることと詳しい内容を持つ画面の理由へ変わる性質のことである。
pub(crate) trait 誤りを画面の理由にする {
    /// この誤りを、画面の理由へ変える。詳しい内容にはこの誤りの `Display` の文が入る。
    fn to画面の理由(&self) -> 画面の理由;
}
