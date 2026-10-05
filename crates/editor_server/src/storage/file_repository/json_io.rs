//! 構造化データ(JSON)とバイナリ格子の共通の読み書き工程。`世界`・`チャンク`の両モジュールが
//! 解決済みのパスを渡して使う、ファイル保管庫内部の私有ヘルパー(呼び出し連鎖の中の独立した工程。
//! 参照: CLAUDE.md「切り出しの根拠義務」第5項)。

use std::path::Path;

use serde::{Serialize, de::DeserializeOwned};

use crate::storage::{保存要求エラー, 読み込みエラー};
use blitz_atomic_file_write::{一時ファイル経由の書き込み, 親のディレクトリの扱い};

// 保管庫は資源の種類ごとのディレクトリを初回の保存で作るため、親のディレクトリを作る。
const 親を作る一時ファイル経由の書き込み: 一時ファイル経由の書き込み = 一時ファイル経由の書き込み::生成する(親のディレクトリの扱い::無ければ作る);

pub(super) fn json構造体を読む<T: DeserializeOwned>(パス: &Path) -> Result<Option<T>, 読み込みエラー> {
    if !パス.is_file() {
        return Ok(None);
    }
    let 本文 = std::fs::read_to_string(パス)?;
    let 値 = serde_json::from_str(&本文)?;
    Ok(Some(値))
}

pub(super) fn json構造体を保存する<T: Serialize>(パス: &Path, データ: &T) -> Result<(), 保存要求エラー> {
    let 本文 = serde_json::to_string_pretty(データ)?;
    親を作る一時ファイル経由の書き込み.書き込む(パス, 本文.as_bytes())?;
    Ok(())
}

pub(super) fn バイナリを読む(パス: &Path) -> Result<Option<Vec<u8>>, 読み込みエラー> {
    if !パス.is_file() {
        return Ok(None);
    }
    Ok(Some(std::fs::read(パス)?))
}

pub(super) fn バイナリを保存する(パス: &Path, バイト列: &[u8]) -> Result<(), 保存要求エラー> {
    親を作る一時ファイル経由の書き込み.書き込む(パス, バイト列)?;
    Ok(())
}
