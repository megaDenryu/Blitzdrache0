//! @explain @coupled @purpose 全体置換型のダミーの道具の準備。編集ファイルは本文1つのメモであり、コマンドの素データは「メモ全体の新しい本文」、道具のコマンドは置き換える1種類だけである。
//! 本文が空の置き換えは、道具のコアの `checkコマンド` が断る(ゲートウェイは 422 へ変換する)。道具の通信の変換は状態を読まずに包むだけである。
//! ゲートウェイのテストが、全体置換型の道具を HTTP で読み書きするための最小の道具である。製品のコードには入らない。
#![allow(clippy::unwrap_used)]

use std::convert::Infallible;

use blitz_editor_core::{
    ファイルの拡張子, ファイルの種類, ファイルの種類の名前, 保存できるファイル, 保存の内容, 戻した結果, 操作の名前, 編集できるファイル, 読めなかった理由Kind, 読めなかった理由の判定, 適用した結果
};
use blitz_editor_web_core::{道具の種類の名前, 道具の通信の変換};

pub(crate) const 道具の種類: &str = "ダミーの全体置換型";
const 全体置換型のダミーの道具の種類の名前: 道具の種類の名前 = 道具の種類の名前::new(道具の種類);

pub(crate) struct メモ {
    本文: String,
}

#[derive(Debug, thiserror::Error)]
#[error("メモの本文が空である")]
pub(crate) struct メモの確認Error;

impl 編集できるファイル for メモ {
    type コマンド = String;
    type 確認済みの書き換え = String;
    type 取り消しの材料 = String;
    type 変更の範囲 = ();
    type コマンドの確認Error = メモの確認Error;

    fn checkコマンド(&self, コマンド: &String) -> Result<String, メモの確認Error> {
        if コマンド.is_empty() {
            return Err(メモの確認Error);
        }
        Ok(コマンド.clone())
    }

    fn apply確認済みの書き換え(self, 書き換え: String) -> 適用した結果<Self> {
        適用した結果::new(Self { 本文: 書き換え }, self.本文, ())
    }

    fn apply取り消しの材料(self, 材料: String) -> 戻した結果<Self> {
        戻した結果::fromファイルと変更の範囲(Self { 本文: 材料 }, ())
    }
}

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub(crate) struct メモのreadError(serde_json::Error);

impl 読めなかった理由の判定 for メモのreadError {
    fn to読めなかった理由kind(&self) -> 読めなかった理由Kind {
        読めなかった理由Kind::内容破損
    }
}

impl 保存できるファイル for メモ {
    type 保存の内容のreadError = メモのreadError;
    type 使い回す符号化結果 = ();

    fn to保存の内容(&self) -> 保存の内容 {
        保存の内容::new(serde_json::to_vec(&self.本文).unwrap())
    }

    fn try_from保存の内容(内容: &保存の内容) -> Result<Self, メモのreadError> {
        serde_json::from_slice(内容.バイト列()).map(|本文| Self { 本文 }).map_err(メモのreadError)
    }
}

pub(crate) struct 全体置換型のダミーのファイルの種類;

impl ファイルの種類 for 全体置換型のダミーのファイルの種類 {
    type 編集ファイル = メモ;

    fn 種類の名前(&self) -> ファイルの種類の名前 {
        ファイルの種類の名前::from定数(道具の種類)
    }

    fn 拡張子(&self) -> ファイルの拡張子 {
        ファイルの拡張子::new("dummydoc")
    }

    fn 新しい編集ファイル(&self) -> メモ {
        メモ { 本文: "無題".to_string() }
    }

    fn 操作の名前(&self, _コマンド: &String) -> 操作の名前 {
        操作の名前::from文字列("メモの置き換え")
    }
}

pub(crate) struct 全体置換型のダミーの道具;

impl 道具の通信の変換 for 全体置換型のダミーの道具 {
    type 編集ファイル = メモ;
    type 表示用の素データ = String;
    type コマンドの素データ = String;
    type コマンドの素データの変換Error = Infallible;

    fn 道具の種類の名前(&self) -> 道具の種類の名前 {
        全体置換型のダミーの道具の種類の名前
    }

    fn to表示用の素データ(&self, ファイル: &メモ) -> String {
        ファイル.本文.clone()
    }

    fn try_toコマンド(&self, 素データ: String) -> Result<String, Infallible> {
        Ok(素データ)
    }
}
