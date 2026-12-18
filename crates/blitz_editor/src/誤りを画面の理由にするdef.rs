//! @explain 下のクレートの誤りに、エディターの案内の持ち主を付けて「画面に出す理由」を実装する。各実装が書くのは案内だけである。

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
#[path = "誤りを画面の理由にするdef/エディターの停止.rs"]
mod エディターの停止;
#[path = "誤りを画面の理由にするdef/シーンの木の一覧に映す種類def.rs"]
mod シーンの木の一覧に映す種類def;
#[path = "誤りを画面の理由にするdef/プロジェクトの操作.rs"]
mod プロジェクトの操作;
#[path = "誤りを画面の理由にするdef/プロジェクトの目印と一覧.rs"]
mod プロジェクトの目印と一覧;
#[path = "誤りを画面の理由にするdef/新しいプロジェクトの雛形.rs"]
mod 新しいプロジェクトの雛形;
#[path = "誤りを画面の理由にするdef/標準.rs"]
mod 標準;
#[path = "誤りを画面の理由にするdef/編集できるファイルの確認の読み替え.rs"]
mod 編集できるファイルの確認の読み替え;

pub(crate) use シーンの木の一覧に映す種類def::シーンの木の一覧に映す種類;
pub(crate) use 編集できるファイルの確認の読み替え::{コマンドの確認の読み替え, 確認の案内を引けるファイル};

/// @explain エディターの案内の持ち主とは、層6の `blitz_editor` が案内を書く外の誤りに、`画面に出す理由` の型引数として付ける印の型のことである。実行時の値はない。
pub(crate) enum エディターの案内の持ち主 {}
