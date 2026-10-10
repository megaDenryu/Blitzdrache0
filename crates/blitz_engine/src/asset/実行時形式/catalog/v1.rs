//! 版1のカタログと、最新版への変換。版1の容量メタデータは頂点数・インデックス数・展開済みテクスチャバイト数の3つだけを持ち、個体数を持たない。
//! 版1専用のメタデータ型を残して変換で最新版へ写すため、最新版の型に「版1にはこの欄が無い」という分岐が入り込まない。

#[cfg(test)]
#[path = "v1/変換tests.rs"]
mod 変換tests;
#[cfg(test)]
#[path = "v1/write.rs"]
mod write;

use std::collections::HashSet;

use super::super::scene::bytes::読取位置;
use super::super::アセットの実行時形式の読み書きError;
use super::bytes;
use crate::asset::{アセットメタデータdef::アセットメタデータ, catalog::ファイルに書くカタログ, 高さ場の標本数};

/// 版1の容量メタデータ。u64を3つ持つ。テクスチャの欄は版2と同じく展開済みで数えたバイト数である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct メタデータV1 {
    頂点数: u64,
    インデックス数: u64,
    展開済みテクスチャバイト数: u64,
}

impl メタデータV1 {
    /// 版1はインスタンス群を表せないシーン形式と同じ時期の版であるため、個体数は0が正しい値である。
    fn into最新(self) -> アセットメタデータ {
        アセットメタデータ {
            頂点数: self.頂点数,
            インデックス数: self.インデックス数,
            テクスチャ格納バイト数: self.展開済みテクスチャバイト数,
            個体数: 0,
            高さ場の標本数: 高さ場の標本数::new(0),
        }
    }
}

/// 版1の項目1件の最小バイト数。メタデータ以外の最小長へu64を3つ足した値である。
const 項目最小長: usize = bytes::メタデータ以外の項目最小長 + 24;

pub(super) fn try_カタログ内容を読む(内容: &[u8]) -> Result<ファイルに書くカタログ, アセットの実行時形式の読み書きError> {
    let mut 入力 = 読取位置::new(内容);
    let 項目数 = 入力.try_件数(項目最小長)?;
    let mut id一覧 = HashSet::with_capacity(項目数);
    let mut カタログ = ファイルに書くカタログ::empty();
    for _ in 0..項目数 {
        let (id文字列, id, 実行時パス, 依存一覧) = bytes::try_項目本体を読む(&mut 入力)?;
        if !id一覧.insert(id文字列) {
            return Err(アセットの実行時形式の読み書きError::カタログID重複);
        }
        let メタデータ = メタデータV1 {
            頂点数: 入力.try_u64()?,
            インデックス数: 入力.try_u64()?,
            展開済みテクスチャバイト数: 入力.try_u64()?,
        };
        カタログ.詳細を登録する(id, 実行時パス, 依存一覧, メタデータ.into最新());
    }
    入力.check完了()?;
    Ok(カタログ)
}
