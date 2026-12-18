//! @explain @see WAVの中身: WAV のバイト列を解析して取り出した、形式と標本のバイト列。WAV から音の波形を作る途中の中間データである(判断3)。
//! RIFF の見出しを読み、本体の塊のうち最初の `fmt ` と最初の `data` を使い、ほかの塊(LIST・fact など)は飛ばす。途中で切れたファイルは断る。

#[path = "wavの中身def/riffの塊def.rs"]
mod riffの塊def;
#[path = "wavの中身def/riffの塊の読み手def.rs"]
mod riffの塊の読み手def;
#[path = "wavの中身def/wavの形式def.rs"]
mod wavの形式def;
#[path = "wavの中身def/リトルエンディアンのバイト列def.rs"]
mod リトルエンディアンのバイト列def;

use riffの塊の読み手def::RIFFの塊の読み手;
use wavの形式def::WAVの形式;
use リトルエンディアンのバイト列def::リトルエンディアンのバイト列;

use crate::{WAVを読めないError, 音の波形};

const RIFFの見出しの長さ: usize = 8;

/// @explain WAVの中身とは、WAV のバイト列から取り出した、受け取る形の形式と、`data` の塊の中身のバイト列の組のことである。
#[derive(Debug)]
pub(crate) struct WAVの中身<'a> {
    形式: WAVの形式,
    標本のバイト列: &'a [u8],
}

impl<'a> WAVの中身<'a> {
    /// @explain @contract WAV のバイト列を解析する。受け取る形でなければ、どこがどう違うかを表すエラーを返す。
    pub(crate) fn try_parseバイト列(バイト列: &'a [u8]) -> Result<Self, WAVを読めないError> {
        let mut 形式 = None;
        let mut 標本のバイト列 = None;
        for 塊 in RIFFの塊の読み手::new(try_parse_riffの見出し(バイト列)?) {
            let 塊 = 塊?;
            if 形式.is_none() && 塊.名前が一致するか(b"fmt ") {
                形式 = Some(WAVの形式::try_parse形式の塊(塊.中身())?);
            } else if 標本のバイト列.is_none() && 塊.名前が一致するか(b"data") {
                標本のバイト列 = Some(塊.中身());
            }
        }
        Ok(Self {
            形式: 形式.ok_or(WAVを読めないError::形式の塊が無い)?,
            標本のバイト列: 標本のバイト列.ok_or(WAVを読めないError::データの塊が無い)?,
        })
    }

    /// @explain @contract 標本のバイト列を16ビットの整数の標本列に読み替え、音の波形にする。標本の途中で終わっているか、音の波形の不変条件を破るならエラーを返す。
    pub(crate) fn try_into音の波形(self) -> Result<音の波形, WAVを読めないError> {
        let (標本バイトの組list, 余り) = self.標本のバイト列.as_chunks::<2>();
        if !余り.is_empty() {
            return Err(WAVを読めないError::標本が途中で切れている {
                バイト数: self.標本のバイト列.len()
            });
        }
        let 標本列 = 標本バイトの組list.iter().map(|組| i16::from_le_bytes(*組)).collect();
        Ok(音の波形::try_new(self.形式.標本化周波数(), self.形式.チャンネルの数(), 標本列)?)
    }
}

// @explain @contract RIFF の見出し(名前 `RIFF` と長さの宣言)と形式の種類 `WAVE` を解析し、その後ろの本体を返す。長さの宣言より後ろのバイトは読まない。
fn try_parse_riffの見出し(バイト列: &[u8]) -> Result<&[u8], WAVを読めないError> {
    let 見出し = リトルエンディアンのバイト列::new(バイト列);
    if 見出し.塊の名前(0) != Some(*b"RIFF") {
        return Err(WAVを読めないError::RIFFの塊で始まっていない);
    }
    let Some(宣言した長さ) = 見出し.u32の値(4) else {
        return Err(WAVを読めないError::塊が途中で切れている {
            塊の名前: "RIFF".to_owned(),
            宣言したバイト数: RIFFの見出しの長さ,
            残りのバイト数: バイト列.len(),
        });
    };
    let 長さ = usize::try_from(宣言した長さ).unwrap_or(usize::MAX);
    let Some(中身) = 見出し.部分バイト列(RIFFの見出しの長さ, 長さ) else {
        return Err(WAVを読めないError::塊が途中で切れている {
            塊の名前: "RIFF".to_owned(),
            宣言したバイト数: 長さ,
            残りのバイト数: バイト列.len().saturating_sub(RIFFの見出しの長さ),
        });
    };
    中身.strip_prefix(b"WAVE".as_slice()).ok_or(WAVを読めないError::WAVEの形式でない)
}
