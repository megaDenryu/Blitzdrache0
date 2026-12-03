//! 目録のwriteError: 目録を書き出す実行ファイルが、目録のファイルを書けない理由。利用者が直すことを示すため、走らせ方と、断った型と欄を文に出す。

use std::fmt;

use blitz_file::{ルートの生成Error, 絶対ディレクトリパス, 絶対ファイルパス};
use blitz_game_catalog::目録に載せる型Listの変換Error;

// 目録のwriteErrorとは、目録を書き出す実行ファイルが目録のファイルを書けない理由のことである。入出力の失敗を持つので Clone を持たず、設計解釈マーカーを付けない。
#[derive(Debug)]
pub(crate) enum 目録のwriteError {
    引数が合わない,                                            // 引数がプロジェクトフォルダーの1つでない
    プロジェクトフォルダーのパスが合わない(ルートの生成Error), // 引数を絶対パスにできない
    プロジェクトフォルダーが無い(絶対ディレクトリパス),
    目録を作れない(目録に載せる型Listの変換Error),
    ファイルに書けない { ファイル: 絶対ファイルパス, 理由: std::io::Error },
}

impl fmt::Display for 目録のwriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::引数が合わない => write!(f, "引数にプロジェクトフォルダーを1つ書く。走らせ方: cargo run -p blitz_game_catalog_export --features editor -- <プロジェクトフォルダー>"),
            Self::プロジェクトフォルダーのパスが合わない(理由) => write!(f, "プロジェクトフォルダーのパスを読めない: {理由}"),
            Self::プロジェクトフォルダーが無い(フォルダー) => write!(f, "プロジェクトフォルダー {フォルダー} が無い"),
            Self::目録を作れない(理由) => write!(f, "{理由}"),
            Self::ファイルに書けない { ファイル, 理由 } => write!(f, "目録のファイル {ファイル} に書けない: {理由}"),
        }
    }
}
