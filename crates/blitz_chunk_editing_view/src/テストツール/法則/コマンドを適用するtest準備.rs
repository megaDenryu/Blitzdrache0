//! 世界のファイルへ世界のファイルのコマンドを確かめてから適用し、適用した後のファイルを返す関数。法則の回帰テストが、ファイルを組み立てる手順に使う。
#![allow(clippy::unwrap_used)]

use blitz_chunk_editing_core::{世界のファイル, 世界のファイルCommand};
use blitz_editor_core::編集できるファイル;

pub(super) fn ファイルへコマンドを適用して新しいファイルを返す(ファイル: 世界のファイル, コマンド: 世界のファイルCommand) -> 世界のファイル {
    let 確かめた = ファイル.checkコマンド(&コマンド).unwrap();
    ファイル.apply確かめた適用(確かめた).分解する().0
}
