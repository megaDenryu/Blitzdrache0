//! 名前付きの一時ファイルへ書いた内容を、ハードリンクで目印として公開する境界。公開先が在れば上書きせず、書く途中の内容も目印の名前では見えない。

use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use super::プロジェクトの目印のパスの宣言::プロジェクトの目印のパス;
use super::{目印のwriteError, 目印を作った結果};

pub(super) fn try_書く(パス: &プロジェクトの目印のパス, 内容: &[u8]) -> Result<目印を作った結果, 目印のwriteError> {
    match std::fs::symlink_metadata(パス.目印().外部の道具へ渡すパス()) {
        Ok(_) => return Ok(目印を作った結果::既にある),
        Err(理由) if 理由.kind() == ErrorKind::NotFound => {}
        Err(理由) => return Err(理由.into()),
    }
    let mut ファイル = OpenOptions::new().write(true).create_new(true).open(パス.公開前の目印().外部の道具へ渡すパス())?;
    let 結果 = ファイル.write_all(内容).and_then(|()| ファイル.sync_all());
    drop(ファイル);
    let 結果 = 結果.and_then(|()| std::fs::hard_link(パス.公開前の目印().外部の道具へ渡すパス(), パス.目印().外部の道具へ渡すパス()));
    if let Err(理由) = パス.公開前の目印().try_消す() {
        log::warn!("[blitz_editor] 公開前の目印 {} を消せなかった: {理由}", パス.公開前の目印());
    }
    match 結果 {
        Ok(()) => Ok(目印を作った結果::作った),
        Err(理由) if 理由.kind() == ErrorKind::AlreadyExists => Ok(目印を作った結果::既にある),
        Err(理由) => Err(理由.into()),
    }
}
