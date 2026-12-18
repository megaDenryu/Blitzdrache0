//! @explain 声のフォルダーの問題: 声のフォルダーを読んだときに見つかった、1つの問題。

use std::fmt;

use blitz_audio::WAVを読めないError;
use blitz_design::{MValueObject, M不変Data};
use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};
use blitz_rpg_conversation::台詞の識別子のparseError;

/// @proof @contract 声のフォルダーの問題とは、声のフォルダーを読んだときに見つかった問題の1件のことである。声のフォルダーの読み込みは、最初の1件で止めずに、見つかった問題を全部並べる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 声のフォルダーの問題 {
    フォルダーを読めない {
        フォルダー: 絶対ディレクトリパス,
        説明: String,
    },
    ファイルを読めない {
        ファイル: 絶対ファイルパス,
        説明: String,
    },
    /// @contract 声のファイルの名前(拡張子を除いた部分)が、16桁の小文字の16進数の台詞の識別子でなかった。
    名前が台詞の識別子でない {
        ファイル: 絶対ファイルパス,
        理由: 台詞の識別子のparseError,
    },
    WAVを読めない {
        ファイル: 絶対ファイルパス,
        理由: WAVを読めないError,
    },
}

impl M不変Data for 声のフォルダーの問題 {}
impl MValueObject for 声のフォルダーの問題 {}

impl 声のフォルダーの問題 {
    /// @contract @explain 入出力の問題(フォルダーの中身を並べられない・ファイルを読めない)か。名前の誤りと WAV として読めないことは、ファイルを直すまで変わらない内容の問題であり、偽を返す。入出力の問題は、ほかの道具がファイルを一時的に開いているだけでも起きるので、呼ぶ側が時間を置いて試し直せる。
    pub fn 入出力の問題か(&self) -> bool {
        match self {
            Self::フォルダーを読めない { .. } | Self::ファイルを読めない { .. } => true,
            Self::名前が台詞の識別子でない { .. } | Self::WAVを読めない { .. } => false,
        }
    }
}

impl fmt::Display for 声のフォルダーの問題 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::フォルダーを読めない { フォルダー, 説明 } => write!(書き先, "声のフォルダー {フォルダー} の中身を並べられない: {説明}"),
            Self::ファイルを読めない { ファイル, 説明 } => write!(書き先, "声のファイル {ファイル} を読めない: {説明}"),
            Self::名前が台詞の識別子でない { ファイル, 理由 } => write!(書き先, "声のファイル {ファイル} の名前が台詞の識別子でない: {理由}"),
            Self::WAVを読めない { ファイル, 理由 } => write!(書き先, "声のファイル {ファイル} をWAVとして読めない: {理由}"),
        }
    }
}
