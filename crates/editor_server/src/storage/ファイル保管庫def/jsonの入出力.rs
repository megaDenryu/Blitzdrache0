//! @explain @see @coupled 構造化データ(JSON)とバイナリ格子の共通の読み書き工程。`世界`・`チャンク`の両モジュールが
//! 宣言から組み立てたファイルを渡して使う、ファイル保管庫内部の私有ヘルパー(呼び出し連鎖の中の独立した工程。
//! 参照: `.claude/規約/コード/分割.md` の「切り出しの根拠義務」第5項)。

use blitz_file::絶対ファイルパス;
use serde::{Serialize, de::DeserializeOwned};

use crate::storage::{保存要求Error, 正本ファイルのreadError};

pub(super) fn try_json構造体を読む<T: DeserializeOwned>(ファイル: &絶対ファイルパス) -> Result<Option<T>, 正本ファイルのreadError> {
    if !ファイル.在るか() {
        return Ok(None);
    }
    let 本文 = ファイル.try_read文字列()?;
    let 値 = serde_json::from_str(&本文)?;
    Ok(Some(値))
}

pub(super) fn try_json構造体を保存する<T: Serialize>(ファイル: &絶対ファイルパス, データ: &T) -> Result<(), 保存要求Error> {
    let 本文 = serde_json::to_string_pretty(データ)?;
    ファイル.try_親のディレクトリを作って一時ファイル経由で書き込む(本文.as_bytes())?;
    Ok(())
}

pub(super) fn try_バイナリを読む(ファイル: &絶対ファイルパス) -> Result<Option<Vec<u8>>, 正本ファイルのreadError> {
    if !ファイル.在るか() {
        return Ok(None);
    }
    Ok(Some(ファイル.try_readバイト列()?))
}

pub(super) fn try_バイナリを保存する(ファイル: &絶対ファイルパス, バイト列: &[u8]) -> Result<(), 保存要求Error> {
    ファイル.try_親のディレクトリを作って一時ファイル経由で書き込む(バイト列)?;
    Ok(())
}
