//! @purpose @contract 1つの座標の読込で、チャンクの中身をどう読んだかと、読んだ中身のファイルのバイト数。中身を読めなかったときも地形の読込は成功として運び、事由だけを添える(参照: `_doc/設計/チャンクストリーミング.md` の見出し「チャンク目録」)。

use blitz_design::MResult;

use crate::streaming::チャンクの中身のread_error::チャンクの中身のreadError;
use crate::実行用プレハブ;

/// @explain チャンクの中身の読込Resultとは、ワーカーが1つの座標の中身のファイルを読んだ帰結(無い・読めた・読めなかった)のことである。読めたときだけ、読んだファイルのバイト数を持つ。
#[derive(Debug)]
pub enum チャンクの中身の読込Result {
    無し, // 目録の項目が中身を持たない
    読めた { 中身: 実行用プレハブ, 読んだバイト数: usize },
    読めなかった(チャンクの中身のreadError), // ファイルが無い・種別か形式版が違う・壊れている
}

impl MResult for チャンクの中身の読込Result {}

impl チャンクの中身の読込Result {
    /// @contract 読込量に足すバイト数。読めなかった中身と無い中身は0 である。読めなかったファイルは、読込量にもディスク読込の累計にも数えない。
    pub fn 読んだバイト数(&self) -> usize {
        match self {
            Self::読めた { 読んだバイト数, .. } => *読んだバイト数,
            Self::無し | Self::読めなかった(_) => 0,
        }
    }

    /// @explain 読めた中身を値で返す。中身が無ければ値なしを、読めなかったら事由を返す。
    pub fn try_into読めた中身(self) -> Result<Option<実行用プレハブ>, チャンクの中身のreadError> {
        match self {
            Self::無し => Ok(None),
            Self::読めた { 中身, .. } => Ok(Some(中身)),
            Self::読めなかった(事由) => Err(事由),
        }
    }
}
