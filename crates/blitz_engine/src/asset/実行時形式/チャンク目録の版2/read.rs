//! @explain 版2のチャンク目録から一辺と項目を検査して復元する。

use super::super::scene::bytes::読取位置;
use super::super::チャンク目録の実行時形式の読み書きerror::チャンク目録の実行時形式の読み書きError;
use crate::asset::id::アセットID;
use crate::asset::実行時形式::{アセットの実行時形式の読み書きError, バイト列の読み書きError};
use crate::streaming::{チャンク一辺, チャンク目録};
use crate::チャンク座標;

/// @explain 座標のu64表現8バイトと、アセットIDの長さ4バイト。
const 項目最小長: usize = 12;

pub(super) fn try_チャンク目録内容を読む(内容: &[u8]) -> Result<チャンク目録, アセットの実行時形式の読み書きError> {
    let mut 入力 = 読取位置::new(内容);
    let 一辺 = チャンク一辺::try_new(入力.try_f32()?).map_err(|_| チャンク目録の実行時形式の読み書きError::一辺の長さ不正)?;
    let 項目数 = 入力.try_件数(項目最小長)?;
    let mut 目録 = チャンク目録::from一辺(一辺);
    for _ in 0..項目数 {
        let 番号 = 入力.try_u64()?;
        let 長さ = 入力.try_usize()?;
        let 文字列 = std::str::from_utf8(入力.try_バイト列(長さ)?).map_err(|_| バイト列の読み書きError::不正な文字列)?;
        let アセット = アセットID::try_new(文字列).map_err(|_| バイト列の読み書きError::不正な文字列)?;
        目録.try_登録する(チャンク座標::番号から復元する(番号), アセット).map_err(|_| チャンク目録の実行時形式の読み書きError::座標重複(番号))?;
    }
    入力.check完了()?;
    Ok(目録)
}
