//! 1つのコンパイル入口と、段の指定と、出力名を保持する不変の指定。

use std::process::Command;

use super::コンパイル結果のファイル名::コンパイル結果のファイル名;

pub(super) struct エントリ指定 {
    エントリ名: &'static str,
    ステージ: &'static str,
    出力ファイル名: コンパイル結果のファイル名,
}

impl エントリ指定 {
    pub(super) const fn コンピュートを指定する(エントリ名: &'static str, 出力ファイル名: コンパイル結果のファイル名) -> Self {
        Self {
            エントリ名,
            ステージ: "compute",
            出力ファイル名,
        }
    }

    pub(super) const fn 頂点を指定する(出力ファイル名: コンパイル結果のファイル名) -> Self {
        Self {
            エントリ名: "vertexMain",
            ステージ: "vertex",
            出力ファイル名,
        }
    }

    pub(super) const fn 画素段を指定する(エントリ名: &'static str, 出力ファイル名: コンパイル結果のファイル名) -> Self {
        Self {
            エントリ名,
            ステージ: "fragment",
            出力ファイル名,
        }
    }

    pub(super) fn コンパイル引数へ加える(&self, コマンド: &mut Command) {
        コマンド.args(["-entry", self.エントリ名]).args(["-stage", self.ステージ]);
    }

    pub(super) fn エントリ名(&self) -> &'static str {
        self.エントリ名
    }

    pub(super) fn 出力ファイル名(&self) -> コンパイル結果のファイル名 {
        self.出力ファイル名
    }
}
