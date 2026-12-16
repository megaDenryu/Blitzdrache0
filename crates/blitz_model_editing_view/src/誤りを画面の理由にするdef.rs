//! 下のクレートの誤りに、モデル編集の読み替えを付けて「画面に出す理由」を実装する。各実装が書くのは案内だけである。

#[path = "誤りを画面の理由にするdef/blitz_game_catalog.rs"]
mod blitz_game_catalog;
#[path = "誤りを画面の理由にするdef/blitz_model_editing_core.rs"]
mod blitz_model_editing_core;
#[path = "誤りを画面の理由にするdef/blitz_prefab_editing_core.rs"]
mod blitz_prefab_editing_core;
#[path = "誤りを画面の理由にするdef/blitz_scene_conversion.rs"]
mod blitz_scene_conversion;

/// 外の誤りのための書き手。実行時の値はない。
pub enum モデル編集の読み替え {}
