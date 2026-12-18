//! @explain チャンク目録から一辺と、座標ごとの地形と任意の中身の項目を検査して復元する。

use super::super::scene::bytes::読取位置;
use super::super::チャンク目録の実行時形式の読み書きerror::チャンク目録の実行時形式の読み書きError;
use super::中身の有無;
use crate::asset::id::アセットID;
use crate::asset::実行時形式::{アセットの実行時形式の読み書きError, バイト列の読み書きError};
use crate::streaming::{チャンク一辺, チャンク目録, チャンク目録の項目};
use crate::チャンク座標;

/// @explain 座標のu64表現8バイトと、地形のアセットIDの長さ4バイトと、中身の有無1バイト。
const 項目最小長: usize = 13;

pub(super) fn try_チャンク目録内容を読む(内容: &[u8]) -> Result<チャンク目録, アセットの実行時形式の読み書きError> {
    let mut 入力 = 読取位置::new(内容);
    let 一辺 = チャンク一辺::try_new(入力.try_f32()?).map_err(|_| チャンク目録の実行時形式の読み書きError::一辺の長さ不正)?;
    let 項目数 = 入力.try_件数(項目最小長)?;
    let mut 目録 = チャンク目録::from一辺(一辺);
    for _ in 0..項目数 {
        let 番号 = 入力.try_u64()?;
        let 項目 = try_項目を読む(&mut 入力)?;
        目録.try_登録する(チャンク座標::番号から復元する(番号), 項目).map_err(|_| チャンク目録の実行時形式の読み書きError::座標重複(番号))?;
    }
    入力.check完了()?;
    Ok(目録)
}

fn try_項目を読む(入力: &mut 読取位置<'_>) -> Result<チャンク目録の項目, アセットの実行時形式の読み書きError> {
    let 項目 = チャンク目録の項目::from地形(try_アセットidを読む(入力)?);
    match 入力.try_u8()? {
        中身の有無::無し => Ok(項目),
        中身の有無::有り => Ok(項目.with中身(try_アセットidを読む(入力)?)),
        不正な値 => Err(チャンク目録の実行時形式の読み書きError::中身の有無の値不正(不正な値).into()),
    }
}

fn try_アセットidを読む(入力: &mut 読取位置<'_>) -> Result<アセットID, バイト列の読み書きError> {
    let 長さ = 入力.try_usize()?;
    let 文字列 = std::str::from_utf8(入力.try_バイト列(長さ)?).map_err(|_| バイト列の読み書きError::不正な文字列)?;
    アセットID::try_new(文字列).map_err(|_| バイト列の読み書きError::不正な文字列)
}
