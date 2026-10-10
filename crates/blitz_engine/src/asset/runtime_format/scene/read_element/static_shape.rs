//! 静的物理形状の節の読み取り。版7が描画対象・スキン・アニメーションの後ろへ足した節であり、版6までは節そのものが無い。
//!
//! 版6までを「衝突対象0件」として読むのは既定値の無言の適用ではない。版6は建物の静的物理形状を焼かない時期の版であり、
//! その時期の生成物には静的な衝突対象が実際に1件も無いためである。カタログの版1が個体数を0として最新版へ変換するのと同じ論理である。
//! 参照: `_doc/設計/アセット実行時形式.md`「シーン内容の版7」

use blitz_math::{クォータニオン, メートル, ローカル, 位置};

use super::super::super::アセットの実行時形式の読み書きError;
use super::super::bytes::読取位置;
use crate::static_shape::{チャンクの静的物理形状, 任意姿勢の直方体, 子形状識別子, 直方体の軸ごとの半分の長さ, 衝突対象の子形状, 衝突対象の安定識別子, 静的な衝突対象};

/// 子形状1件の最小バイト数。子形状識別子4 + 中心12 + 回転16 + 軸ごとの半分の長さ12 の合計である。
const 子形状長: usize = 44;

/// 衝突対象1件の最小バイト数。安定識別子の長さ4 + 子形状数4 + 子形状1件の合計である。
const 衝突対象最小長: usize = 4 + 4 + 子形状長;

pub(in crate::asset::runtime_format::scene) type 静的物理形状の節を読む工程 = fn(&mut 読取位置<'_>) -> Result<チャンクの静的物理形状, アセットの実行時形式の読み書きError>;

pub(in crate::asset::runtime_format::scene) fn try_版6までの静的物理形状を読む(_入力: &mut 読取位置<'_>) -> Result<チャンクの静的物理形状, アセットの実行時形式の読み書きError> {
    Ok(チャンクの静的物理形状::empty())
}

pub(in crate::asset::runtime_format::scene) fn try_版7の静的物理形状を読む(入力: &mut 読取位置<'_>) -> Result<チャンクの静的物理形状, アセットの実行時形式の読み書きError> {
    let 対象数 = 入力.try_件数(衝突対象最小長)?;
    let mut 衝突対象一覧 = Vec::with_capacity(対象数);
    for _ in 0..対象数 {
        衝突対象一覧.push(try_衝突対象を読む(入力)?);
    }
    Ok(チャンクの静的物理形状::try_from衝突対象一覧(衝突対象一覧)?)
}

fn try_衝突対象を読む(入力: &mut 読取位置<'_>) -> Result<静的な衝突対象, アセットの実行時形式の読み書きError> {
    let 文字列の長さ = 入力.try_usize()?;
    let 文字列 = std::str::from_utf8(入力.try_バイト列(文字列の長さ)?).map_err(|_| アセットの実行時形式の読み書きError::不正な文字列)?;
    let 安定識別子 = 衝突対象の安定識別子::try_new(文字列)?;
    let 子形状数 = 入力.try_件数(子形状長)?;
    let mut 子形状一覧 = Vec::with_capacity(子形状数);
    for _ in 0..子形状数 {
        子形状一覧.push(try_子形状を読む(入力)?);
    }
    Ok(静的な衝突対象::try_from安定識別子と子形状一覧(安定識別子, 子形状一覧)?)
}

fn try_子形状を読む(入力: &mut 読取位置<'_>) -> Result<衝突対象の子形状, アセットの実行時形式の読み書きError> {
    let 識別子 = 子形状識別子::from番号(入力.try_u32()?);
    let 中心 = 位置::new(メートル::new(入力.try_f32()?), メートル::new(入力.try_f32()?), メートル::new(入力.try_f32()?));
    let 回転 = クォータニオン::<ローカル, ローカル>::try_new(入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?).map_err(|_| crate::static_shape::静的物理形状の生成Error::回転を正規化できない)?;
    let 半分の長さ = 直方体の軸ごとの半分の長さ::try_new([メートル::new(入力.try_f32()?), メートル::new(入力.try_f32()?), メートル::new(入力.try_f32()?)]).map_err(crate::static_shape::静的物理形状の生成Error::from)?;
    let 直方体 = 任意姿勢の直方体::try_new(中心, 回転, 半分の長さ).map_err(crate::static_shape::静的物理形状の生成Error::from)?;
    Ok(衝突対象の子形状::from識別子と直方体(識別子, 直方体))
}
