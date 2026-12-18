//! @purpose @explain 保存の形の往復の回帰テストが共有する準備。保存の形の見出しを組む関数と、バイト列からシーンのファイルを読む関数。

use blitz_editor_core::{保存できるファイル, 保存の内容};

use crate::{シーンのファイル, シーンのファイルのreadError};

// @explain @contract 保存の形の見出し。固定識別値 BLITZCHK と、詰めたバージョン(上位8ビットがリリースバージョン、下位8ビットが開発バージョン)のリトルエンディアンの2バイト。
pub(super) fn 見出し(詰めたバージョン: u16) -> Vec<u8> {
    let mut バイト列 = b"BLITZCHK".to_vec();
    バイト列.extend(詰めたバージョン.to_le_bytes());
    バイト列
}

pub(super) fn 保存の形として読む(バイト列: Vec<u8>) -> Result<シーンのファイル, シーンのファイルのreadError> {
    シーンのファイル::try_from保存の内容(&保存の内容::new(バイト列))
}
