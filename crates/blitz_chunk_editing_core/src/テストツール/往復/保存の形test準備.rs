//! 保存の形の往復の回帰テストが共有する準備。保存の形の見出しを組む関数と、バイト列から世界のファイルを読む関数。

use blitz_editor_core::{保存できるファイル, 保存の内容};

use crate::{世界のファイル, 世界のファイルのreadError};

// 保存の形の見出し。固定識別値 BLITZCHK と、版の番号のリトルエンディアンの2バイト。
pub(super) fn 見出し(版の番号: u16) -> Vec<u8> {
    let mut バイト列 = b"BLITZCHK".to_vec();
    バイト列.extend(版の番号.to_le_bytes());
    バイト列
}

pub(super) fn 保存の形として読む(バイト列: Vec<u8>) -> Result<世界のファイル, 世界のファイルのreadError> {
    世界のファイル::try_from保存の内容(&保存の内容::new(バイト列))
}
