//! 確認用の道具: 画面なしの起動だけが登録する、確認用の最小の道具。文書保管型であり、編集ファイルは文字列1つ、コマンドは「文字列全体を新しい文字列へ置き換える」1種類である。
//!
//! 段1は本物の道具を持たない。`cargo xtask editor-web-check` が、この道具で編集ファイルを新しく作り・置き換え・取り消し・やり直し・保存して、ゲートウェイを通した読み書きを確かめる。
//! 段3で本物の道具ができたら、`cargo xtask editor-web-check` の確認をそちらへ移し、この道具を消す。ウィンドウのある起動には登録しない。
//! 保存の形は文字列そのものの UTF-8 である。

use std::convert::Infallible;
use std::string::FromUtf8Error;

use blitz_editor_core::{ファイルの拡張子, 保存できるファイル, 保存の内容, 戻した結果, 編集できるファイル, 適用した結果};
use blitz_editor_web_core::{道具の種類の名前, 道具の通信の変換};

/// 確認用の道具の種類の名前。`cargo xtask editor-web-check` が同じ名前で道具を指す。xtask が持つ同じ値とずれると、`cargo xtask editor-web-check` が道具の名前の違いで落ちる。
const 確認用の道具の種類の語: &str = "確認用のメモ";
/// 確認用の道具の編集ファイルの拡張子(点を除く)。`cargo xtask editor-web-check` が同じ拡張子で保存先を作る。xtask が持つ同じ値とずれると、`cargo xtask editor-web-check` が拡張子の違いで落ちる。
const 確認用の拡張子の語: &str = "blitzcheck";

/// 確認用のメモとは、確認用の道具の編集ファイルであり、文字列1つのことである。
pub(super) struct 確認用のメモ {
    本文: String,
}

/// 確認用のメモの置き換えのコマンドとは、文字列全体を新しい文字列へ置き換える、確認用の道具のただ1つのコマンドのことである。
#[derive(Clone)]
pub(super) struct 確認用のメモの置き換えのコマンド(String);

impl 編集できるファイル for 確認用のメモ {
    type コマンド = 確認用のメモの置き換えのコマンド;
    type 確かめた適用 = String;
    type 取り消しの材料 = String;
    type 変更の範囲 = ();
    type コマンドの確認Error = Infallible;

    fn checkコマンド(&self, コマンド: &確認用のメモの置き換えのコマンド) -> Result<String, Infallible> {
        Ok(コマンド.0.clone())
    }

    fn apply確かめた適用(self, 確かめた適用: String) -> 適用した結果<Self> {
        適用した結果::new(Self { 本文: 確かめた適用 }, self.本文, ())
    }

    fn 取り消しの材料で戻す(self, 材料: String) -> 戻した結果<Self> {
        戻した結果::new(Self { 本文: 材料 }, ())
    }
}

impl 保存できるファイル for 確認用のメモ {
    type 保存の内容の読み込みError = FromUtf8Error;

    fn to保存の内容(&self) -> 保存の内容 {
        保存の内容::new(self.本文.clone().into_bytes())
    }

    fn try_from保存の内容(内容: &保存の内容) -> Result<Self, FromUtf8Error> {
        Ok(Self {
            本文: String::from_utf8(内容.バイト列().to_vec())?,
        })
    }
}

/// 確認用のメモの道具とは、確認用のメモを道具の通信の変換として登録するための値のことである。
pub(super) struct 確認用のメモの道具;

impl 道具の通信の変換 for 確認用のメモの道具 {
    type 編集ファイル = 確認用のメモ;
    type 表示用の素データ = String;
    type コマンドの素データ = String;
    type コマンドの素データの変換Error = Infallible;

    fn 道具の種類の名前(&self) -> 道具の種類の名前 {
        道具の種類の名前::new(確認用の道具の種類の語)
    }

    fn 拡張子(&self) -> ファイルの拡張子 {
        ファイルの拡張子::new(確認用の拡張子の語)
    }

    fn 新しい編集ファイル(&self) -> 確認用のメモ {
        確認用のメモ { 本文: String::new() }
    }

    fn to表示用の素データ(&self, ファイル: &確認用のメモ) -> String {
        ファイル.本文.clone()
    }

    fn try_toコマンド(&self, 素データ: String) -> Result<確認用のメモの置き換えのコマンド, Infallible> {
        Ok(確認用のメモの置き換えのコマンド(素データ))
    }
}
