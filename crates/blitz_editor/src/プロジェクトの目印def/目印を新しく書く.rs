//! @explain @rejected @external 目印が無いときだけ、利用者ごとの設定と同じ一時ファイル経由の書き込みで目印を書く境界。目印が既に在れば作らず、書く途中の内容は目印の名前では見えない。ハードリンクは FAT・exFAT で失敗するため使わない。

use super::プロジェクトの目印のパスの宣言::プロジェクトの目印のパス;
use super::{目印のwriteError, 目印を作った結果};
use std::io::ErrorKind;

pub(super) fn try_書く(パス: &プロジェクトの目印のパス, 内容: &[u8]) -> Result<目印を作った結果, 目印のwriteError> {
    match std::fs::symlink_metadata(パス.目印().外部の道具へ渡すパス()) {
        Ok(_) => return Ok(目印を作った結果::既にある),
        Err(理由) if 理由.kind() == ErrorKind::NotFound => {}
        Err(理由) => return Err(理由.into()),
    }
    パス.目印().try_親のディレクトリを作って一時ファイル経由で書き込む(内容)?;
    Ok(目印を作った結果::作った)
}
