//! ブラウザが使う TypeScript の型の本文を、Rust の型から組み立てる値。機能 `typescript` のときだけある。
//!
//! Web の契約と道具のクレートは、それぞれ自分の実行ファイルで、生成する型を1つずつ足してこの本文を作り、標準出力へ出す。ファイルへ書くことと、ディスクの写しとの照合は xtask が持つ。製品のクレートがリポジトリの置き場を知らないようにするためである。
//! 番号(識別子と版。Rust では u64)は `number` にする。ts-rs の既定の `bigint` は、ブラウザの `JSON.parse` が作る値と合わないためである。
//! `TS::decl` は import 文を作らないため、1つの本文の中の型だけが互いを参照できる。道具の素データの型は、道具のクレートの本文の中で閉じる。
//! 道具の通信の変換の trait には `TS` の境界を足さず、道具を足すメソッドだけが素データに `TS` を求める。trait に足すと、Web の契約と全部の道具のクレートが ts-rs に常に依存するためである。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第2段の実装の設計.md`「持ち主と依存の向き」「生成した型」。

#[cfg(test)]
#[path = "typescriptの本文def/typescriptの本文足場tests.rs"]
mod typescriptの本文足場tests;

use ts_rs::{Config, TS};

use crate::道具の通信の変換;

const 手で書き換えない旨の注記: &str = "// このファイルは ts-rs で Rust の型から生成したものである。手で書き換えない。\n\
// 生成し直す手順(リポジトリの根で実行する):\n\
//   cargo xtask contract-export\n";

/// TypeScriptの本文とは、生成したファイルの先頭の注記に、Rust の型から作った TypeScript の宣言と道具の種類の名前の定数を、足した順に続けた文のことである。
pub struct TypeScriptの本文 {
    本文: String,
    設定: Config,
}

impl TypeScriptの本文 {
    /// 手で書き換えない旨の注記と、生成し直すコマンドだけを持つ本文を作る。
    pub fn new() -> Self {
        let mut 本文 = String::from(手で書き換えない旨の注記);
        本文.push('\n');
        Self {
            本文,
            設定: Config::new().with_large_int("number"),
        }
    }

    /// 型の宣言を1つ足した本文。宣言が参照する型は、同じ本文へ足す。
    #[must_use]
    pub fn with型の宣言<型: TS>(mut self) -> Self {
        let 宣言 = 型::decl(&self.設定);
        self.行を足す(&format!("export {宣言}"));
        self
    }

    /// 道具の種類の名前の定数と、表示用の素データとコマンドの素データの型の別名を足した本文。名前は `〈道具の種類の名前〉の道具の種類の名前`・`〈道具の種類の名前〉の道具の表示用の素データ`・`〈道具の種類の名前〉の道具のコマンドの素データ` である。
    /// 素データの型が宣言を要るなら(Rust の構造体や列挙なら)、その宣言は道具のクレートが `with型の宣言` で同じ本文へ足す。
    #[must_use]
    pub fn with道具の素データ<変換>(mut self, 変換: &変換) -> Self
    where
        変換: 道具の通信の変換,
        変換::表示用の素データ: TS,
        変換::コマンドの素データ: TS,
    {
        let 名前 = 変換.道具の種類の名前().to_string();
        assert!(
            識別子に使える名前か(&名前),
            "道具の種類の名前 {名前} が TypeScript の識別子の頭に使えない。道具の種類の名前は字と数字と下線だけで、数字で始まらないという不変条件に違反した"
        );
        let 表示用の素データ = <変換::表示用の素データ as TS>::name(&self.設定);
        let コマンドの素データ = <変換::コマンドの素データ as TS>::name(&self.設定);
        self.行を足す(&format!("export const {名前}の道具の種類の名前 = \"{名前}\" as const;"));
        self.行を足す(&format!("export type {名前}の道具の表示用の素データ = {表示用の素データ};"));
        self.行を足す(&format!("export type {名前}の道具のコマンドの素データ = {コマンドの素データ};"));
        self
    }

    /// 本文を標準出力へそのまま出す。xtask がこの出力をファイルへ書くか、ディスクの写しと比べる。
    pub fn print(&self) {
        print!("{}", self.本文);
    }

    fn 行を足す(&mut self, 行: &str) {
        self.本文.push_str(行);
        self.本文.push('\n');
    }
}

impl Default for TypeScriptの本文 {
    fn default() -> Self {
        Self::new()
    }
}

// 道具の種類の名前を、定数と型の別名の名前の頭として、引用符も逃がしも無しにそのまま書けるか。
fn 識別子に使える名前か(名前: &str) -> bool {
    名前.chars().next().is_some_and(|最初の字| !最初の字.is_numeric()) && 名前.chars().all(|字| 字.is_alphanumeric() || 字 == '_')
}
