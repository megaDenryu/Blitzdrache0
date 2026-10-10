//! カタログ項目のうち版で変わらない部分(安定ID・実行時パス・ソース依存一覧)の読み書き。
//! 実行時パスはカタログの並ぶディレクトリからの相対ファイルパスであり、斜線で区切った表記で書いて読む。読んだ表記がルートの外を指すか名前の規則を破れば `不正なパス` で拒む。
//! 版で変わるのは末尾の容量メタデータだけであるため、それ以外の並びを決める箇所をここ1つに閉じる。

use std::path::{Path, PathBuf};

use blitz_file::相対ファイルパス;

use super::super::scene::bytes::{書込先, 読取位置};
use super::super::アセットの実行時形式の読み書きError;
use crate::asset::{catalog_entry::カタログ項目, id::アセットID};

/// 容量メタデータを除いた項目1件の最小バイト数。ID長4 + パス長4 + 依存数4に、最短のIDとパスを足した値である。
pub(super) const メタデータ以外の項目最小長: usize = 14;

pub(super) fn try_項目本体を読む(入力: &mut 読取位置<'_>) -> Result<(String, アセットID, 相対ファイルパス, Vec<PathBuf>), アセットの実行時形式の読み書きError> {
    let id文字列 = try_文字列を読む(入力)?.to_string();
    let id = アセットID::try_new(&id文字列).map_err(|_| アセットの実行時形式の読み書きError::不正な文字列)?;
    let 実行時パス = 相対ファイルパス::try_from斜線で区切った表記(try_文字列を読む(入力)?).map_err(|_| アセットの実行時形式の読み書きError::不正なパス)?;
    let 依存数 = 入力.try_件数(5)?;
    let mut 依存一覧 = Vec::with_capacity(依存数);
    for _ in 0..依存数 {
        依存一覧.push(PathBuf::from(try_文字列を読む(入力)?));
    }
    Ok((id文字列, id, 実行時パス, 依存一覧))
}

pub(super) fn try_項目本体を書く(出力: &mut 書込先, id: &アセットID, 項目: &カタログ項目<相対ファイルパス>) -> Result<(), アセットの実行時形式の読み書きError> {
    try_文字列を書く(出力, id.文字列を返す())?;
    try_文字列を書く(出力, &項目.実行時パス().to_string())?;
    出力.try_件数(項目.ソース依存一覧().len())?;
    for 依存 in 項目.ソース依存一覧() {
        try_パスを書く(出力, 依存)?;
    }
    Ok(())
}

/// 安定IDの昇順に並べた全項目。集合を決定的なバイト列にする唯一の順序である。
pub(super) fn 安定id順に並べる(カタログ: &crate::asset::catalog::ファイルに書くカタログ) -> Vec<(&アセットID, &カタログ項目<相対ファイルパス>)> {
    let mut 一覧: Vec<_> = カタログ.全項目を走査する().collect();
    一覧.sort_by(|(左, _), (右, _)| 左.文字列を返す().cmp(右.文字列を返す()));
    一覧
}

fn try_文字列を読む<'a>(入力: &mut 読取位置<'a>) -> Result<&'a str, アセットの実行時形式の読み書きError> {
    let 長さ = 入力.try_usize()?;
    std::str::from_utf8(入力.try_バイト列(長さ)?).map_err(|_| アセットの実行時形式の読み書きError::不正な文字列)
}

fn try_パスを書く(出力: &mut 書込先, パス: &Path) -> Result<(), アセットの実行時形式の読み書きError> {
    let 文字列 = パス.to_str().ok_or(アセットの実行時形式の読み書きError::不正なパス)?.replace('\\', "/");
    try_文字列を書く(出力, &文字列)
}

fn try_文字列を書く(出力: &mut 書込先, 値: &str) -> Result<(), アセットの実行時形式の読み書きError> {
    出力.try_件数(値.len())?;
    出力.バイト列(値.as_bytes());
    Ok(())
}
