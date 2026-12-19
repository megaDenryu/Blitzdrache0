//! @explain @rejected 共有DLLの依存の包含の確認Error: ゲームのDLLが共有DLLのクレートの写しを自分の中に持つことになる依存を見つけた理由と、確認に要る共有DLLのクレートが解決した依存に無い理由。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。

use std::fmt;

use super::解決したパッケージdef::解決したパッケージ;

#[derive(Debug)]
pub(crate) enum 共有DLLの依存の包含の確認Error {
    共有DLLのクレートが無い {
        名前: &'static str,
    },
    ゲームのDLLのパッケージが無い {
        名前: String,
    },
    ゲームのクレートが無い {
        識別: 解決したパッケージ,
    },
    照らすゲームのクレートが無い {
        ゲームのdllのパッケージ: String,
    },
    含まれない依存 {
        共有dllのクレート: &'static str,
        組list: Vec<(String, 解決したパッケージ)>,
    },
}

impl std::error::Error for 共有DLLの依存の包含の確認Error {}

impl fmt::Display for 共有DLLの依存の包含の確認Error {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::共有DLLのクレートが無い { 名前 } => write!(書き手, "共有DLLのクレート {名前} が cargo metadata の解決した依存に無いため、ゲームのクレートの依存を含むかを確かめられない"),
            Self::ゲームのDLLのパッケージが無い { 名前 } => write!(書き手, "ゲームのDLLのパッケージ {名前} が cargo metadata のパッケージに無いため、依存を確かめられない"),
            Self::ゲームのクレートが無い { 識別 } => write!(書き手, "ゲームのDLLのパッケージが依存するゲームのクレート {識別} が cargo metadata のパッケージに無いため、依存を確かめられない"),
            Self::照らすゲームのクレートが無い { ゲームのdllのパッケージ } => write!(
                書き手,
                "ゲームのDLLのパッケージ {ゲームのdllのパッケージ} が、共有DLLのクレートのほかに依存するワークスペースのメンバー(ゲームのクレート)を持たないため、何も照らせていない"
            ),
            Self::含まれない依存 { 共有dllのクレート, 組list } => {
                writeln!(
                    書き手,
                    "共有DLLのクレート {共有dllのクレート} の依存に、ゲームのクレートの依存(ワークスペースのメンバーでないもの)が無い(ゲームのDLLがそのクレートの写しを自分の中に持ち、`log` のような大域の状態がプロセスに2つできる)。共有DLLの依存へ足す(エンジンの変更になる):"
                )?;
                for (ゲームのクレート, 依存) in 組list {
                    writeln!(書き手, "  ゲームのクレート {ゲームのクレート} の依存 {依存}")?;
                }
                Ok(())
            }
        }
    }
}
