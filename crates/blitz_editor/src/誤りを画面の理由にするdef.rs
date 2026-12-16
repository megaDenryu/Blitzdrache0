//! 下のクレートの誤りに、エディターの読み替えを付けて「画面に出す理由」を実装する。各実装が書くのは案内だけである。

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
#[path = "誤りを画面の理由にするdef/プロジェクトの目印と一覧.rs"]
mod プロジェクトの目印と一覧;
#[path = "誤りを画面の理由にするdef/標準.rs"]
mod 標準;
#[path = "誤りを画面の理由にするdef/編集できるファイルの確認の読み替え.rs"]
mod 編集できるファイルの確認の読み替え;

pub(crate) use 編集できるファイルの確認の読み替え::コマンドの確認の読み替え;

/// 外の誤りのための書き手。実行時の値はない。
pub(crate) enum エディターの読み替え {}
