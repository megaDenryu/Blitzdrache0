//! @explain @contract 下のクレートの誤りに、モデル編集の案内の持ち主を付けて「画面に出す理由」を実装する。各実装が書くのは案内だけである。

#[path = "誤りを画面の理由にするdef/blitz_game_catalog.rs"]
mod blitz_game_catalog;
#[path = "誤りを画面の理由にするdef/blitz_model_editing_core.rs"]
mod blitz_model_editing_core;
#[path = "誤りを画面の理由にするdef/blitz_prefab_editing_core.rs"]
mod blitz_prefab_editing_core;
#[path = "誤りを画面の理由にするdef/blitz_scene_conversion.rs"]
mod blitz_scene_conversion;

/// @explain モデル編集の案内の持ち主とは、層5の `blitz_model_editing_view` が案内を書く外の誤りに、`画面に出す理由` の型引数として付ける印の型のことである。実行時の値はない。
pub enum モデル編集の案内の持ち主 {}
