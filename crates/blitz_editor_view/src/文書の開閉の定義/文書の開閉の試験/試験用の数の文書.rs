//! 試験用の数の文書: 文書の開閉の試験が開いて閉じて保存する、1バイトの数だけを持つ編集文書と、その文書を開いた文書の開閉を試験ごとの置き場で作る段取り。
//! コマンドは数を置き換える1つだけであり、取り消しの材料は置き換える前の数である。保存の内容はその数の1バイトであり、長さが1でない内容は読めない。
#![cfg(test)]
#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use blitz_editor_core::{保存できる文書, 保存の内容, 保存先, 履歴の上限の件数, 戻した結果, 文書の拡張子, 編集できる文書, 適用した結果};

use crate::{ダイアログへの決め打ちの答え, 文書の操作の結果, 文書の選び方, 文書の開閉};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 試験用の数の文書(pub(super) u8);

#[derive(Debug, thiserror::Error)]
#[error("保存の内容が1バイトでない")]
pub(super) struct 数の文書を読めない理由;

impl 編集できる文書 for 試験用の数の文書 {
    type コマンド = u8;
    type 確かめた適用 = u8;
    type 取り消しの材料 = u8;
    type 変更の範囲 = ();
    type 確かめの失敗 = std::convert::Infallible;

    fn コマンドを確かめる(&self, コマンド: &u8) -> Result<u8, std::convert::Infallible> {
        Ok(*コマンド)
    }

    fn 確かめた適用を行う(self, 確かめた適用: u8) -> 適用した結果<Self> {
        適用した結果::生成する(Self(確かめた適用), self.0, ())
    }

    fn 取り消しの材料で戻す(self, 材料: u8) -> 戻した結果<Self> {
        戻した結果::生成する(Self(材料), ())
    }
}

impl 保存できる文書 for 試験用の数の文書 {
    type 読めない理由 = 数の文書を読めない理由;

    fn 保存の内容へ写す(&self) -> 保存の内容 {
        保存の内容::生成する(vec![self.0])
    }

    fn 保存の内容から読む(内容: &保存の内容) -> Result<Self, 数の文書を読めない理由> {
        match 内容.バイト列() {
            [数] => Ok(Self(*数)),
            _ => Err(数の文書を読めない理由),
        }
    }
}

/// 試験の文書の拡張子。新しく作る保存先にも開く保存先にも、文書の開閉がこの拡張子を補う。
const 試験の拡張子: &str = "kazu";

// 試験ごとに別の、プロセスの番号を名前に入れた OS の一時ディレクトリの下の置き場。前の実行が残した置き場は消してから作る。
pub(super) struct 試験の置き場(PathBuf);

impl 試験の置き場 {
    pub(super) fn 空にして作る(試験の名前: &str) -> Self {
        let ディレクトリ = std::env::temp_dir().join(format!("blitz_editor_view_{}_{試験の名前}", std::process::id()));
        if ディレクトリ.exists() {
            std::fs::remove_dir_all(&ディレクトリ).unwrap();
        }
        std::fs::create_dir_all(&ディレクトリ).unwrap();
        Self(ディレクトリ)
    }

    // 置き場の直下の、拡張子を付けない名前の保存先。文書の開閉が拡張子を補う。
    pub(super) fn 保存先(&self, 名前: &str) -> 保存先 {
        保存先::生成する(self.0.join(名前))
    }

    // 文書の開閉が拡張子を補った後の、その名前のファイルのパス。
    pub(super) fn 拡張子付きのパス(&self, 名前: &str) -> PathBuf {
        self.0.join(format!("{名前}.{試験の拡張子}"))
    }

    // その名前のファイルを、拡張子を補った名前で置き場へ書く。開く保存先に使う。
    pub(super) fn ファイルを置く(&self, 名前: &str, 中身: &[u8]) {
        std::fs::write(self.拡張子付きのパス(名前), 中身).unwrap();
    }

    // 親のディレクトリになるはずの名前の場所に普通のファイルを置いた保存先。この保存先へは書き込めない。
    pub(super) fn 親がファイルの保存先(&self) -> 保存先 {
        let 親になるファイル = self.0.join("親になるファイル");
        std::fs::write(&親になるファイル, [0u8]).unwrap();
        保存先::生成する(親になるファイル.join("書きかけ"))
    }

    // その名前のファイルの中身。ファイルが無ければ無い。
    pub(super) fn ファイルの中身(&self, 名前: &str) -> Option<Vec<u8>> {
        std::fs::read(self.拡張子付きのパス(名前)).ok()
    }
}

// 文書の無い開閉をダイアログへの決め打ちの答えで作り、数0の文書を新しく作って数を置き換え、まだ保存していない文書を開いた開閉にする。
pub(super) fn 未保存の数の文書を開いた開閉(答え: ダイアログへの決め打ちの答え, 数: u8) -> 文書の開閉<試験用の数の文書> {
    let mut 開閉 = 文書の開閉::文書の無い状態で作る(文書の選び方::ダイアログへの決め打ちの答えを使う(答え), 文書の拡張子::生成する(試験の拡張子), 履歴の上限の件数::生成する(10).unwrap());
    assert!(matches!(開閉.新しく作る(試験用の数の文書(0)), 文書の操作の結果::文書を開いた));
    開閉.開いている文書を借りる().unwrap().適用する(数).unwrap();
    開閉
}
