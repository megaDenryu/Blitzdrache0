//! @explain @coupled @see 型を生成するクレートの一覧と、1つのクレートの実行ファイルを走らせて TypeScript の本文を受け取る係。`contract-export` と `browser-contract-export` が同じ一覧と同じ走らせ方を使う。
//!
//! 型を生成するクレートは、リポジトリの配置場所を知らず、本文を標準出力へ出すだけである。ファイルの配置先(`editor_browser/src/生成/`)はリポジトリの中のパスの宣言が持つ。
//! 道具のクレートを足すときは、この一覧へ1行足す。足し忘れると生成物のファイルが無く、ブラウザのページの取り込みが型検査で落ちる。生成物はコミットしないため、ブラウザの型を使う手順の前に毎回書き直す。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第2段の実装の設計.md`「生成した型」「検証の手順」。

use std::fmt;
use std::process::Command;

use blitz_file::{名前の生成Error, 絶対ディレクトリパス, 絶対ファイルパス};

use crate::リポジトリのパス::リポジトリの中のパス;

/// @explain 生成物の名前とは、生成した型のファイルの名前から拡張子 `.ts` を除いた部分のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 生成物の名前(&'static str);

impl fmt::Display for 生成物の名前 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        フォーマッタ.write_str(self.0)
    }
}

/// @explain 型を生成するクレートとは、機能 `typescript` の実行ファイルで、ブラウザが使う型の TypeScript の本文を標準出力へ出すクレートのことである。
pub(crate) struct 型を生成するクレート {
    クレートの名前: &'static str,
    実行ファイルの名前: &'static str,
    生成物の名前: 生成物の名前,
}

/// @coupled @contract 型を生成するクレートの一覧。生成物の名前は互いに重ならない。クレートを足すときは、`verify/コード健康診断の段def.rs` の `型を生成する機能` にもそのクレートの機能 `typescript` を足す(足さないと clippy と test がそのクレートの derive と bin を見ない)。
pub(crate) const 型を生成するクレートの一覧: [型を生成するクレート; 4] = [
    型を生成するクレート {
        クレートの名前: "blitz_editor_web_core",
        実行ファイルの名前: "web_core_typescript",
        生成物の名前: 生成物の名前("Webの契約"),
    },
    型を生成するクレート {
        クレートの名前: "blitz_story_editing_web",
        実行ファイルの名前: "story_editing_typescript",
        生成物の名前: 生成物の名前("物語編集"),
    },
    型を生成するクレート {
        クレートの名前: "blitz_spec_editing_web",
        実行ファイルの名前: "spec_editing_typescript",
        生成物の名前: 生成物の名前("仕様編集"),
    },
    型を生成するクレート {
        クレートの名前: "blitz_person_editing_web",
        実行ファイルの名前: "person_editing_typescript",
        生成物の名前: 生成物の名前("人物定義"),
    },
];

impl 型を生成するクレート {
    /// @explain クレートの名前。進み具合と失敗の表示に使う。
    pub(crate) fn クレートの名前(&self) -> &'static str {
        self.クレートの名前
    }

    /// @explain このクレートの生成した型のファイルの、リポジトリの中の配置先。
    pub(crate) fn try_生成物のパス(&self, リポジトリ: &リポジトリの中のパス) -> Result<絶対ファイルパス, 型の本文の生成Error> {
        リポジトリ
            .ブラウザのパッケージ()
            .ソース()
            .生成した型のフォルダー()
            .生成した型(&self.生成物の名前)
            .map_err(型の本文の生成Error::生成物の名前が規則を破る)
    }

    /// @explain リポジトリの根で `cargo run -p <クレート> --features typescript --bin <実行ファイル>` を走らせ、標準出力を本文として受け取る。cargo の進み具合と警告は標準エラー出力へそのまま流す。
    pub(crate) fn try_本文を出させる(&self, リポジトリのルート: &絶対ディレクトリパス) -> Result<String, 型の本文の生成Error> {
        let 出力 = Command::new("cargo")
            .args(["run", "-p", self.クレートの名前, "--features", "typescript", "--bin", self.実行ファイルの名前])
            .current_dir(リポジトリのルート.外部の道具へ渡すパス())
            .stderr(std::process::Stdio::inherit())
            .output()
            .map_err(|原因| 型の本文の生成Error::起動できなかった {
                クレート: self.クレートの名前, 原因
            })?;
        if !出力.status.success() {
            return Err(型の本文の生成Error::失敗した {
                クレート: self.クレートの名前,
                終了状態: 出力.status,
            });
        }
        String::from_utf8(出力.stdout).map_err(|_| 型の本文の生成Error::本文がutf8でない { クレート: self.クレートの名前 })
    }
}

/// @explain 型の本文の生成Errorとは、型を生成するクレートから TypeScript の本文を受け取れない理由のことである。
#[derive(Debug)]
pub(crate) enum 型の本文の生成Error {
    起動できなかった { クレート: &'static str, 原因: std::io::Error },
    失敗した { クレート: &'static str, 終了状態: std::process::ExitStatus },
    本文がutf8でない { クレート: &'static str },
    生成物の名前が規則を破る(名前の生成Error),
}

impl fmt::Display for 型の本文の生成Error {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::起動できなかった { クレート, 原因 } => write!(書き先, "{クレート} の型の本文を出す cargo run を起動できなかった({原因})"),
            Self::失敗した { クレート, 終了状態 } => write!(書き先, "{クレート} の型の本文を出す cargo run が失敗した({終了状態})"),
            Self::本文がutf8でない { クレート } => write!(書き先, "{クレート} が出した型の本文が UTF-8 でない"),
            Self::生成物の名前が規則を破る(理由) => write!(書き先, "生成した型のファイルの名前を作れない({理由})"),
        }
    }
}
