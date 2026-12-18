//! @explain @purpose ファイルのバイト列から地表材質の重み格子を復元する工程。固定識別値と形式版と層数を先に確認し、
//! 諸元の検査を通してから本体の長さを照合する。
//! 未知の版を無言で最新として読まないのは、標本の列が変わったときに壊れた塗り分けを黙って焼くことになるためである。

use blitz_file::絶対ファイルパス;

use super::{ヘッダー長, 固定識別値, 地表材質の重み格子ファイルのreadError, 形式版};
use blitz_terrain_bake::{地表層の数, 地表材質の重み格子, 地表材質の重み格子諸元};

pub fn try_地表材質の重み格子を読み込む(ファイル: &絶対ファイルパス) -> Result<地表材質の重み格子, 地表材質の重み格子ファイルのreadError> {
    let バイト列 = ファイル.try_readバイト列().map_err(|エラー| 地表材質の重み格子ファイルのreadError::ファイル読込失敗(format!("{ファイル}: {エラー}")))?;
    try_バイト列から復元する(&バイト列)
}

pub(super) fn try_バイト列から復元する(バイト列: &[u8]) -> Result<地表材質の重み格子, 地表材質の重み格子ファイルのreadError> {
    let ヘッダー = バイト列.get(0..ヘッダー長).ok_or(地表材質の重み格子ファイルのreadError::ヘッダー不足 { 実長: バイト列.len() })?;
    if ヘッダー.get(0..8) != Some(固定識別値.as_slice()) {
        return Err(地表材質の重み格子ファイルのreadError::固定識別値不一致);
    }
    let バージョン = u32::from_le_bytes(try_ヘッダーの四バイト(ヘッダー, 8)?);
    if バージョン != 形式版 {
        return Err(地表材質の重み格子ファイルのreadError::未対応の形式のバージョン(バージョン));
    }
    let 諸元 = 地表材質の重み格子諸元::try_new(u32::from_le_bytes(try_ヘッダーの四バイト(ヘッダー, 12)?))?;
    let 記録された層数 = usize::from(try_ヘッダーの一バイト(ヘッダー, 16)?);
    if 記録された層数 != 地表層の数 {
        return Err(地表材質の重み格子ファイルのreadError::層数不一致 {
            期待: 地表層の数, 実際: 記録された層数
        });
    }
    let 本体 = バイト列.get(ヘッダー長..).unwrap_or_default();
    Ok(地表材質の重み格子::try_new(諸元, 本体.to_vec())?)
}

fn try_ヘッダーの一バイト(ヘッダー: &[u8], 位置: usize) -> Result<u8, 地表材質の重み格子ファイルのreadError> {
    ヘッダー.get(位置).copied().ok_or(地表材質の重み格子ファイルのreadError::ヘッダー不足 { 実長: ヘッダー.len() })
}

fn try_ヘッダーの四バイト(ヘッダー: &[u8], 位置: usize) -> Result<[u8; 4], 地表材質の重み格子ファイルのreadError> {
    let 範囲 = ヘッダー.get(位置..位置.saturating_add(4)).ok_or(地表材質の重み格子ファイルのreadError::ヘッダー不足 { 実長: ヘッダー.len() })?;
    <[u8; 4]>::try_from(範囲).map_err(|_| 地表材質の重み格子ファイルのreadError::ヘッダー不足 { 実長: ヘッダー.len() })
}
