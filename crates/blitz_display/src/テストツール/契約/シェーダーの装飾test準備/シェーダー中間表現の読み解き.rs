//! @explain @purpose SPIR-Vのバイト列を命令列へ読み解く工程。受け取るのはバイト列、返すのは命令列と、そこから名前と装飾を引く操作である。
//!
//! 読み解きを問い合わせと分けるのは、語の詰め方(先頭5語がヘッダ、以降は語数と命令コードを詰めた1語で始まる可変長の命令)が
//! 何を問い合わせるかと無関係だからである。

use super::シェーダー中間表現の読み解きエラーdef::シェーダー中間表現の読み解きError;

// @explain SPIR-Vの語の列に現れる命令1つ。
pub(in crate::テストツール::契約) struct 命令 {
    pub(in crate::テストツール::契約) 命令コード: u16,
    pub(in crate::テストツール::契約) 語一覧: Vec<u32>,
}

const 命令コード_名前指定: u16 = 5;
const 命令コード_装飾指定: u16 = 71;
const 魔法数: u32 = 0x0723_0203;

pub(in crate::テストツール::契約) fn try_命令へ読み解く(spirv: &[u8]) -> Result<Vec<命令>, シェーダー中間表現の読み解きError> {
    let 語一覧 = try_語へ分解する(spirv)?;
    let mut 命令一覧 = Vec::new();
    let mut 位置 = 5usize;
    while 位置 < 語一覧.len() {
        let 語数 = usize::try_from(語一覧[位置] >> 16).unwrap_or(0);
        let 命令コード = u16::try_from(語一覧[位置] & 0xFFFF).unwrap_or(0);
        if 語数 == 0 || 位置 + 語数 > 語一覧.len() {
            break;
        }
        命令一覧.push(命令 {
            命令コード,
            語一覧: 語一覧[位置 + 1..位置 + 語数].to_vec(),
        });
        位置 += 語数;
    }
    Ok(命令一覧)
}

// @external OpNameの語は[対象id, 文字列...]の順に並ぶ。文字列はナル終端のUTF-8を語へ詰めたものである。
pub(super) fn try_名前からidを参照する(命令一覧: &[命令], 名前: &str) -> Result<u32, シェーダー中間表現の読み解きError> {
    for 命令 in 命令一覧 {
        if 命令.命令コード != 命令コード_名前指定 || 命令.語一覧.is_empty() {
            continue;
        }
        if 文字列へ戻す(&命令.語一覧[1..]) == 名前 {
            return Ok(命令.語一覧[0]);
        }
    }
    Err(シェーダー中間表現の読み解きError::名前の宣言が無い { 名前: 名前.to_string() })
}

// @external SPIR-Vの装飾BuiltInの値と組み込みPositionの値。
const 装飾種別_組み込み変数: u32 = 11;
const 組み込み変数種別_位置: u32 = 0;

// @contract 位置の組み込み出力として装飾された変数のid。頂点段のSPIR-Vには必ず1つある。
pub(in crate::テストツール::契約) fn try_位置の組み込み出力のidを参照する(命令一覧: &[命令]) -> Result<u32, シェーダー中間表現の読み解きError> {
    命令一覧
        .iter()
        .filter(|命令| 命令.命令コード == 命令コード_装飾指定 && 命令.語一覧.len() >= 3)
        .find(|命令| 命令.語一覧[1] == 装飾種別_組み込み変数 && 命令.語一覧[2] == 組み込み変数種別_位置)
        .map(|命令| 命令.語一覧[0])
        .ok_or(シェーダー中間表現の読み解きError::位置の組み込み出力の宣言が無い)
}

// @external OpDecorateの語は[対象id, 装飾, 追加の値...]の順に並ぶ。
pub(in crate::テストツール::契約) fn 装飾の付いたidを集める(命令一覧: &[命令], 装飾: u32) -> Vec<u32> {
    命令一覧
        .iter()
        .filter(|命令| 命令.命令コード == 命令コード_装飾指定 && 命令.語一覧.len() >= 2 && 命令.語一覧[1] == 装飾)
        .map(|命令| 命令.語一覧[0])
        .collect()
}

fn try_語へ分解する(spirv: &[u8]) -> Result<Vec<u32>, シェーダー中間表現の読み解きError> {
    if !spirv.len().is_multiple_of(4) || spirv.len() < 20 {
        return Err(シェーダー中間表現の読み解きError::語の列として読めないバイト長 { バイト長: spirv.len() });
    }
    let 語一覧: Vec<u32> = spirv.chunks_exact(4).map(|塊| u32::from_le_bytes([塊[0], 塊[1], 塊[2], 塊[3]])).collect();
    if 語一覧[0] != 魔法数 {
        return Err(シェーダー中間表現の読み解きError::魔法数が合わない { 実測: 語一覧[0] });
    }
    Ok(語一覧)
}

fn 文字列へ戻す(語一覧: &[u32]) -> String {
    let バイト列: Vec<u8> = 語一覧.iter().flat_map(|語| 語.to_le_bytes()).take_while(|バイト| *バイト != 0).collect();
    String::from_utf8_lossy(&バイト列).into_owned()
}
