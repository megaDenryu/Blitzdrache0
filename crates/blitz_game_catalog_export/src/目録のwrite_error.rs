//! @explain @purpose 目録のwriteError: 目録を書き出す実行ファイルが、目録のファイルを書けない理由。利用者が原因を直せるように、実行方法と、エラーになった型と欄をメッセージに出す。

use std::fmt;

use blitz_file::{ルートの生成Error, 絶対ディレクトリパス, 絶対ファイルパス};
use blitz_game_catalog::目録に載せる型Listの変換Error;

// @proof @purpose 目録のwriteErrorとは、目録を書き出す実行ファイルが目録のファイルを書けない理由のことである。入出力の失敗を持つので Clone を持たず、設計解釈マーカーを付けない。
#[derive(Debug)]
pub(crate) enum 目録のwriteError {
    引数の数が合わない,                                            // 引数がプロジェクトフォルダー1つだけになっていない
    プロジェクトフォルダーを絶対パスにできない(ルートの生成Error), // 起動引数を絶対パスに変換できない
    プロジェクトフォルダーが無い(絶対ディレクトリパス),
    目録を作れない(目録に載せる型Listの変換Error),
    作業フォルダーを作れない { フォルダー: 絶対ディレクトリパス, 理由: std::io::Error },
    ファイルに書けない { ファイル: 絶対ファイルパス, 理由: std::io::Error },
}

impl fmt::Display for 目録のwriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::引数の数が合わない => write!(f, "引数にプロジェクトフォルダーを1つ指定する。実行方法: cargo run -p blitz_game_catalog_export --features editor -- <プロジェクトフォルダー>"),
            Self::プロジェクトフォルダーを絶対パスにできない(理由) => write!(f, "プロジェクトフォルダーのパスを絶対パスにできない: {理由}"),
            Self::プロジェクトフォルダーが無い(フォルダー) => write!(f, "プロジェクトフォルダー {フォルダー} が無い"),
            Self::目録を作れない(理由) => write!(f, "{理由}"),
            Self::作業フォルダーを作れない { フォルダー, 理由 } => write!(f, "作業フォルダー {フォルダー} を作れない: {理由}"),
            Self::ファイルに書けない { ファイル, 理由 } => write!(f, "目録のファイル {ファイル} に書き込めない: {理由}"),
        }
    }
}
