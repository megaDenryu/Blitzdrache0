//! @explain @contract @rejected @purpose 取り込みの確認Error: 組んだ4つの成果物の取り込みの表が、開発中のビルドの組み(本体と開発用のエディターとゲームのDLLが共有DLLを、4つが同じ標準ライブラリのDLLを取り込む)から外れた理由。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。

use std::fmt;

use blitz_file::絶対ファイルパス;

use crate::peの表の読み取り::{DLLの名前, PEの表のparseError};

#[derive(Debug)]
pub(crate) enum 取り込みの確認Error {
    表を読めなかった {
        ファイル: 絶対ファイルパス,
        理由: PEの表のparseError,
    },
    共有DLLを取り込まない {
        ファイル: 絶対ファイルパス,
        共有dllの名前: &'static str,
    },
    標準ライブラリのDLLが1つに決まらない {
        ファイル: 絶対ファイルパス,
        取り込みlist: Vec<DLLの名前>,
    },
    標準ライブラリのDLLが食い違う {
        先のファイル: 絶対ファイルパス,
        先の名前: DLLの名前,
        後のファイル: 絶対ファイルパス,
        後の名前: DLLの名前,
    },
    公開表が無い {
        ファイル: 絶対ファイルパス,
    },
}

impl std::error::Error for 取り込みの確認Error {}

impl fmt::Display for 取り込みの確認Error {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::表を読めなかった { ファイル, 理由 } => write!(書き手, "{ファイル} の取り込みの表を読めなかった: {理由}"),
            Self::共有DLLを取り込まない { ファイル, 共有dllの名前 } => {
                write!(書き手, "{ファイル} が共有DLL {共有dllの名前} を取り込んでいない。開発中のビルドの組み(`-C prefer-dynamic` と feature `試遊`)から外れた")
            }
            Self::標準ライブラリのDLLが1つに決まらない { ファイル, 取り込みlist } => {
                let 名前list: Vec<String> = 取り込みlist.iter().map(ToString::to_string).collect();
                write!(書き手, "{ファイル} が取り込む標準ライブラリのDLLが1つに決まらない(取り込み: [{}])", 名前list.join(", "))
            }
            Self::標準ライブラリのDLLが食い違う {
                先のファイル,
                先の名前,
                後のファイル,
                後の名前,
            } => {
                write!(書き手, "取り込む標準ライブラリのDLLが食い違う({先のファイル} は {先の名前}、{後のファイル} は {後の名前})")
            }
            Self::公開表が無い { ファイル } => write!(書き手, "共有DLL {ファイル} に公開表が無く、公開名の数を数えられない"),
        }
    }
}
