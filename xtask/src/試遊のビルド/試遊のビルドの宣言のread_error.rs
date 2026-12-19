//! @explain @rejected 試遊のビルドの宣言のreadError: 組むワークスペースのルートの `Cargo.toml` の `[workspace.metadata."試遊のビルド"]` を読めなかった理由。どの鍵が誤りかと `Cargo.toml` のパスを、cargo の「パッケージが見つからない」より先に人へ伝える。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。

use std::fmt;

use blitz_file::{名前の生成Error, 絶対ファイルパス};

#[derive(Debug)]
pub(crate) enum 試遊のビルドの宣言のreadError {
    鍵が無いか文字列でない {
        鍵: &'static str,
        cargoの設定ファイル: 絶対ファイルパス,
    },
    パッケージがメンバーに無い {
        鍵: &'static str,
        パッケージ: String,
        cargoの設定ファイル: 絶対ファイルパス,
    },
    実行ファイルがパッケージに無い {
        鍵: &'static str,
        パッケージ: String,
        実行ファイル: String,
        cargoの設定ファイル: 絶対ファイルパス,
    },
    ゲームのDLLのファイル名にできない {
        パッケージ: String,
        理由: 名前の生成Error,
    },
}

impl std::error::Error for 試遊のビルドの宣言のreadError {}

impl fmt::Display for 試遊のビルドの宣言のreadError {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::鍵が無いか文字列でない { 鍵, cargoの設定ファイル } => {
                write!(書き手, "{cargoの設定ファイル} の [workspace.metadata.\"試遊のビルド\"] に、鍵 \"{鍵}\" の文字列が無い")
            }
            Self::パッケージがメンバーに無い {
                鍵, パッケージ, cargoの設定ファイル
            } => {
                write!(書き手, "{cargoの設定ファイル} の鍵 \"{鍵}\" が指すパッケージ {パッケージ} は、このワークスペースのメンバーに無い")
            }
            Self::実行ファイルがパッケージに無い {
                鍵,
                パッケージ,
                実行ファイル,
                cargoの設定ファイル,
            } => {
                write!(書き手, "{cargoの設定ファイル} の鍵 \"{鍵}\" が指す実行ファイル {実行ファイル} は、パッケージ {パッケージ} に無い")
            }
            Self::ゲームのDLLのファイル名にできない { パッケージ, 理由 } => write!(書き手, "ゲームのDLLのパッケージ {パッケージ} の名前から DLL のファイル名を作れない: {理由}"),
        }
    }
}
