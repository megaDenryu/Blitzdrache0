//! 版3のカタログと最新版への変換。版3は世界の由来と高さ場標本数を持たない。

#[cfg(test)]
#[path = "v3/変換tests.rs"]
mod 変換tests;
#[cfg(test)]
#[path = "v3/write.rs"]
mod write;

use std::collections::HashSet;
use std::path::PathBuf;

use blitz_file::相対ファイルパス;

use super::super::scene::bytes::読取位置;
use super::super::アセットの実行時形式の読み書きError;
use super::bytes;
use crate::asset::{アセットID, アセットメタデータ, ファイルに書くカタログ, 高さ場の標本数};

struct カタログ項目V3 {
    id: アセットID,
    実行時パス: 相対ファイルパス,
    依存一覧: Vec<PathBuf>,
    メタデータ: アセットメタデータ,
}

struct カタログV3(Vec<カタログ項目V3>);

impl カタログV3 {
    fn into最新(self) -> ファイルに書くカタログ {
        let mut 最新 = ファイルに書くカタログ::empty();
        for 項目 in self.0 {
            最新.詳細を登録する(項目.id, 項目.実行時パス, 項目.依存一覧, 項目.メタデータ);
        }
        最新
    }
}

const 項目最小長: usize = bytes::メタデータ以外の項目最小長 + 32;

pub(super) fn try_カタログ内容を読む(内容: &[u8]) -> Result<ファイルに書くカタログ, アセットの実行時形式の読み書きError> {
    let mut 入力 = 読取位置::new(内容);
    let 項目数 = 入力.try_件数(項目最小長)?;
    let mut id一覧 = HashSet::with_capacity(項目数);
    let mut 項目一覧 = Vec::with_capacity(項目数);
    for _ in 0..項目数 {
        let (id文字列, id, 実行時パス, 依存一覧) = bytes::try_項目本体を読む(&mut 入力)?;
        if !id一覧.insert(id文字列) {
            return Err(アセットの実行時形式の読み書きError::カタログID重複);
        }
        項目一覧.push(カタログ項目V3 {
            id,
            実行時パス,
            依存一覧,
            メタデータ: アセットメタデータ {
                頂点数: 入力.try_u64()?,
                インデックス数: 入力.try_u64()?,
                テクスチャ格納バイト数: 入力.try_u64()?,
                個体数: 入力.try_u64()?,
                高さ場の標本数: 高さ場の標本数::new(0),
            },
        });
    }
    入力.check完了()?;
    Ok(カタログV3(項目一覧).into最新())
}
