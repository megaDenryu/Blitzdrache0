//! @explain @contract 版4のプリミティブ列を読む工程。受け取るのは読取位置と読み終えたインデックス一覧と頂点数、返すのは非空のプリミティブ列である。
//! 区間がインデックス一覧に収まること、および頂点基準を加えたインデックスが頂点数に収まることをここで確認する。

use super::super::bytes::読取位置;
use crate::asset::メッシュの形の確認::{checkプリミティブの件数, check区間};
use crate::asset::メッシュプリミティブdef::メッシュプリミティブ;
use crate::asset::実行時形式::{シーン内容の読み書きError, バイト列の読み書きError};
use crate::asset::材質スロットの識別子::材質スロットID;

/// @explain プリミティブ1件の実行時形式でのバイト数。インデックス開始・インデックス数・頂点基準・材質スロットIDの各u32で16バイトになる。
pub(super) const プリミティブ長: usize = 16;

pub(super) fn try_読む(入力: &mut 読取位置<'_>, インデックス一覧: &[u32], 頂点数: usize) -> Result<Vec<メッシュプリミティブ>, シーン内容の読み書きError> {
    let 件数 = 入力.try_件数(プリミティブ長)?;
    checkプリミティブの件数(件数)?;
    let mut プリミティブ列 = Vec::with_capacity(件数);
    for _ in 0..件数 {
        let 開始 = usize::try_from(入力.try_u32()?).map_err(|_| バイト列の読み書きError::長さ表現不能)?;
        let 数 = usize::try_from(入力.try_u32()?).map_err(|_| バイト列の読み書きError::長さ表現不能)?;
        let プリミティブ = メッシュプリミティブ {
            インデックス開始: 開始,
            インデックス数: 数,
            頂点基準: 入力.try_u32()?,
            材質スロット: 材質スロットID::new(入力.try_u32()?),
        };
        check区間(&プリミティブ, インデックス一覧, 頂点数)?;
        プリミティブ列.push(プリミティブ);
    }
    Ok(プリミティブ列)
}
