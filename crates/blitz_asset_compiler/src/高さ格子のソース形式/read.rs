//! @explain @purpose @rejected ファイルのバイト列から高さ格子を復元する工程。固定識別値と形式版を先に確認し、諸元の検査を通してから本体の長さを照合する。
//! 未知の版を無言で最新として読まないのは、標本の列が変わったときに壊れた地形を黙って焼くことになるためである。

use blitz_file::絶対ファイルパス;
use blitz_math::メートル;

use super::{ヘッダー長, 固定識別値, 形式版, 高さ格子ファイルのreadError};
use blitz_terrain_bake::{高さ格子, 高さ格子エラー, 高さ格子諸元};

pub fn try_高さ格子を読み込む(ファイル: &絶対ファイルパス) -> Result<高さ格子, 高さ格子ファイルのreadError> {
    let バイト列 = ファイル.try_readバイト列().map_err(|エラー| 高さ格子ファイルのreadError::ファイル読込失敗(format!("{ファイル}: {エラー}")))?;
    try_バイト列から復元する(&バイト列)
}

fn try_バイト列から復元する(バイト列: &[u8]) -> Result<高さ格子, 高さ格子ファイルのreadError> {
    let ヘッダー = バイト列.get(0..ヘッダー長).ok_or(高さ格子ファイルのreadError::ヘッダー不足 { 実長: バイト列.len() })?;
    if ヘッダー.get(0..8) != Some(固定識別値.as_slice()) {
        return Err(高さ格子ファイルのreadError::固定識別値不一致);
    }
    let バージョン = u32::from_le_bytes(try_ヘッダーの四バイト(ヘッダー, 8)?);
    if バージョン != 形式版 {
        return Err(高さ格子ファイルのreadError::未対応の形式のバージョン(バージョン));
    }
    let 諸元 = try_諸元を読む(ヘッダー)?;
    let 期待本体長 = 諸元.try_to_usizeの標本数()?.saturating_mul(4);
    let 本体 = バイト列.get(ヘッダー長..).unwrap_or_default();
    if 本体.len() != 期待本体長 {
        return Err(高さ格子ファイルのreadError::本体長不一致 { 期待: 期待本体長, 実際: 本体.len() });
    }
    Ok(高さ格子::try_new(諸元, try_高さ一覧を読む(本体)?)?)
}

fn try_諸元を読む(ヘッダー: &[u8]) -> Result<高さ格子諸元, 高さ格子ファイルのreadError> {
    let 辺分割数 = u16::from_le_bytes([try_ヘッダーの一バイト(ヘッダー, 12)?, try_ヘッダーの一バイト(ヘッダー, 13)?]);
    let 重なり幅 = try_ヘッダーの一バイト(ヘッダー, 14)?;
    let 一辺メートル = f32::from_le_bytes(try_ヘッダーの四バイト(ヘッダー, 15)?);
    Ok(高さ格子諸元::try_new(辺分割数, 重なり幅, 一辺メートル)?)
}

fn try_高さ一覧を読む(本体: &[u8]) -> Result<Vec<メートル>, 高さ格子ファイルのreadError> {
    let mut 結果 = Vec::with_capacity(本体.len() / 4);
    for 塊 in 本体.chunks_exact(4) {
        let 値 = <[u8; 4]>::try_from(塊).map_err(|_| 高さ格子ファイルのreadError::本体長不一致 { 期待: 4, 実際: 塊.len() })?;
        結果.push(メートル::try_new(f32::from_le_bytes(値)).map_err(|エラー| 高さ格子ファイルのreadError::値が不正(高さ格子エラー::from(エラー)))?);
    }
    Ok(結果)
}

fn try_ヘッダーの一バイト(ヘッダー: &[u8], 位置: usize) -> Result<u8, 高さ格子ファイルのreadError> {
    ヘッダー.get(位置).copied().ok_or(高さ格子ファイルのreadError::ヘッダー不足 { 実長: ヘッダー.len() })
}

fn try_ヘッダーの四バイト(ヘッダー: &[u8], 位置: usize) -> Result<[u8; 4], 高さ格子ファイルのreadError> {
    let 範囲 = ヘッダー.get(位置..位置.saturating_add(4)).ok_or(高さ格子ファイルのreadError::ヘッダー不足 { 実長: ヘッダー.len() })?;
    <[u8; 4]>::try_from(範囲).map_err(|_| 高さ格子ファイルのreadError::ヘッダー不足 { 実長: ヘッダー.len() })
}
