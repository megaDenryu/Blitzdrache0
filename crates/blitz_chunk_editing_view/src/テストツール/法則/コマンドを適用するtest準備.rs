//! @explain @purpose 世界のファイルへ世界のファイルのコマンドを検査してから適用し、適用した後のファイルを返す関数。法則の回帰テストが、ファイルを組み立てる手順に使う。
#![allow(clippy::unwrap_used)]

use blitz_chunk_editing_core::{世界のファイル, 世界のファイルCommand};
use blitz_editor_core::編集できるファイル;

pub(super) fn ファイルへコマンドを適用して新しいファイルを返す(ファイル: 世界のファイル, コマンド: 世界のファイルCommand) -> 世界のファイル {
    let 検査済み = ファイル.checkコマンド(&コマンド).unwrap();
    ファイル.apply確認済みの書き換え(検査済み).分解する().0
}
