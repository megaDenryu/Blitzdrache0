//! @explain @contract @see WAVの形式: WAV の `fmt ` の塊から読む、標本化周波数とチャンネルの数。受け取る形(16ビットの整数の PCM・チャンネル1か2・標本化周波数 8000〜192000)でなければ、どこがどう違うかを表すエラーを返す(判断3)。
//! 形式の番号は、整数の PCM の1と、拡張形式(音声形式が PCM のもの)だけを受け取る。

use blitz_design::M不変Data;

use super::リトルエンディアンのバイト列def::リトルエンディアンのバイト列;
use crate::{WAVを読めないError, チャンネルの数, 標本化周波数};

const 整数のPCMの番号: u16 = 1;
const 拡張形式の番号: u16 = 0xFFFE;
const 基本の塊の長さ: usize = 16;
const 拡張形式の塊の長さ: usize = 40;
const 拡張形式の音声形式の位置: usize = 24;
const PCMの識別子: [u8; 16] = [0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71]; // KSDATAFORMAT_SUBTYPE_PCM の GUID をリトルエンディアンで並べたもの
const 標本のビット数: u16 = 16;

/// @explain WAVの形式とは、WAV の `fmt ` の塊が宣言する標本化周波数とチャンネルの数のうち、受け取る形の範囲に入ると検査したもののことである。
#[derive(Debug, Clone, Copy)]
pub(super) struct WAVの形式 {
    標本化周波数: 標本化周波数,
    チャンネルの数: チャンネルの数,
}

impl M不変Data for WAVの形式 {}

impl WAVの形式 {
    /// @explain `fmt ` の塊の中身を解析する。受け取る形でなければ断る。
    pub(super) fn try_parse形式の塊(中身: &[u8]) -> Result<Self, WAVを読めないError> {
        let 塊 = リトルエンディアンのバイト列::new(中身);
        let (Some(形式の番号), Some(チャンネル), Some(毎秒の標本の数), Some(ブロックの大きさ), Some(ビット数)) = (塊.u16の値(0), 塊.u16の値(2), 塊.u32の値(4), 塊.u16の値(12), 塊.u16の値(14)) else {
            return Err(WAVを読めないError::形式の塊が短い {
                実際のバイト数: 中身.len(),
                必要なバイト数: 基本の塊の長さ,
            });
        };
        check形式の番号(形式の番号, &塊)?;
        if ビット数 != 標本のビット数 {
            return Err(WAVを読めないError::標本のビット数が対応外 { ビット数 });
        }
        let チャンネルの数 = チャンネルの数::try_from数(チャンネル)?;
        let 標本化周波数 = 標本化周波数::try_new(毎秒の標本の数)?;
        let 計算したバイト数 = チャンネルの数.数() * (標本のビット数 / 8);
        if ブロックの大きさ != 計算したバイト数 {
            return Err(WAVを読めないError::ブロックの大きさが合わない {
                宣言したバイト数: ブロックの大きさ,
                計算したバイト数,
            });
        }
        Ok(Self { 標本化周波数, チャンネルの数 })
    }

    pub(super) fn 標本化周波数(&self) -> 標本化周波数 {
        self.標本化周波数
    }

    pub(super) fn チャンネルの数(&self) -> チャンネルの数 {
        self.チャンネルの数
    }
}

// @explain @contract 形式の番号が整数の PCM か、音声形式が PCM の拡張形式であるかを検査する。拡張形式は音声形式の GUID まで読むので、40バイトが要る。
fn check形式の番号(形式の番号: u16, 塊: &リトルエンディアンのバイト列) -> Result<(), WAVを読めないError> {
    match 形式の番号 {
        整数のPCMの番号 => Ok(()),
        拡張形式の番号 => match 塊.部分バイト列(拡張形式の音声形式の位置, PCMの識別子.len()) {
            None => Err(WAVを読めないError::形式の塊が短い {
                実際のバイト数: 塊.長さ(),
                必要なバイト数: 拡張形式の塊の長さ,
            }),
            Some(音声形式) if 音声形式 == PCMの識別子 => Ok(()),
            Some(_) => Err(WAVを読めないError::拡張形式の音声形式が対応外),
        },
        _ => Err(WAVを読めないError::形式が対応外 { 形式の番号 }),
    }
}
