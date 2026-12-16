//! 編集できるファイルの確認を、どの画面が読み替えるか。プレハブ・骨格の案内はモデル編集の実装を直接使い、層6に同じ読み替えを作らない。

use blitz_chunk_editing_core::世界のファイルのコマンドの確認Error;
use blitz_editor_view::{画面に出す理由, 画面の案内};
use blitz_model_editing_core::骨格のファイルのコマンドの確認Error;
use blitz_model_editing_view::モデル編集の案内の持ち主;
use blitz_prefab_editing_core::プレハブのコマンドの確認Error;
use blitz_timeline_editing_core::タイムラインのコマンドの確認Error;

use super::エディターの案内の持ち主;

/// コマンドの確認の読み替えとは、ファイルの種類を問わず確認の誤りから案内を引くための、誤りの型と案内の持ち主との対応のことである。
pub(crate) trait コマンドの確認の読み替え: 画面に出す理由<Self::案内の持ち主> {
    type 案内の持ち主;
}

impl コマンドの確認の読み替え for プレハブのコマンドの確認Error {
    type 案内の持ち主 = モデル編集の案内の持ち主;
}

impl コマンドの確認の読み替え for 骨格のファイルのコマンドの確認Error {
    type 案内の持ち主 = モデル編集の案内の持ち主;
}

impl コマンドの確認の読み替え for 世界のファイルのコマンドの確認Error {
    type 案内の持ち主 = エディターの案内の持ち主;
}

impl コマンドの確認の読み替え for タイムラインのコマンドの確認Error {
    type 案内の持ち主 = エディターの案内の持ち主;
}

impl 画面に出す理由<エディターの案内の持ち主> for タイムラインのコマンドの確認Error {
    fn 画面への案内(&self) -> 画面の案内 {
        画面の案内::from定数("その操作は、今のタイムラインの状態では行えません。", "トラックとクリップの位置や範囲を確認してから、もう一度操作してください。")
    }
}
