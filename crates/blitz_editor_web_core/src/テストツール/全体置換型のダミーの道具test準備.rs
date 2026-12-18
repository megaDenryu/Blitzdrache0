//! @explain @purpose 全体置換型のダミーの道具の準備。編集ファイルは題と本文のメモであり、コマンドは「メモ全体を新しい素データで置き換える」1種類だけである。
//! 素データの検査(題が空でないこと)は道具のコアの `checkコマンド` が行い、道具の通信の変換は状態を読まずに包むだけである。
//! 道具の通信の変換の trait と層3のファイルの種類の形が、全体置換型の道具でもコマンド型と同じまま実装できるかを確認するための最小の道具である。製品のコードには入らない。
#![allow(clippy::unwrap_used)]

use std::convert::Infallible;

use blitz_editor_core::{
    ファイルの拡張子, ファイルの種類, ファイルの種類の名前, 保存できるファイル, 保存の内容, 戻した結果, 操作の名前, 編集できるファイル, 読めなかった理由Kind, 読めなかった理由の判定, 適用した結果
};
use serde::{Deserialize, Serialize};

use crate::{道具の種類の名前, 道具の通信の変換};

pub(crate) const 拡張子: ファイルの拡張子 = ファイルの拡張子::new("dummydoc");
pub(crate) const 道具の種類: &str = "ダミーの全体置換型";
pub(crate) const 全体置換型のダミーの道具の種類の名前: 道具の種類の名前 = 道具の種類の名前::new(道具の種類);

// @explain 検査の前の、メモ全体の素データ。通信と保存と表示が同じ形を使う。
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct メモの素データ {
    題: String,
    本文: String,
}

// @contract 検査済みのメモ。題は空でない。
pub(crate) struct メモ {
    素データ: メモの素データ,
}

#[derive(Clone)]
pub(crate) struct メモの置き換えのコマンド(メモの素データ);

#[derive(Debug, thiserror::Error)]
#[error("メモの題が空である")]
pub(crate) struct メモの確認Error;

impl 編集できるファイル for メモ {
    type コマンド = メモの置き換えのコマンド;
    type 確認済みの書き換え = メモの素データ;
    type 取り消しの材料 = メモの素データ;
    type 変更の範囲 = ();
    type コマンドの確認Error = メモの確認Error;

    fn checkコマンド(&self, コマンド: &メモの置き換えのコマンド) -> Result<メモの素データ, メモの確認Error> {
        if コマンド.0.題.is_empty() {
            return Err(メモの確認Error);
        }
        Ok(コマンド.0.clone())
    }

    fn apply確認済みの書き換え(self, 書き換え: メモの素データ) -> 適用した結果<Self> {
        適用した結果::new(Self { 素データ: 書き換え }, self.素データ, ())
    }

    fn apply取り消しの材料(self, 材料: メモの素データ) -> 戻した結果<Self> {
        戻した結果::fromファイルと変更の範囲(Self { 素データ: 材料 }, ())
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
        保存の内容::new(serde_json::to_vec(&self.素データ).unwrap())
    }

    fn try_from保存の内容(内容: &保存の内容) -> Result<Self, メモのreadError> {
        Ok(Self {
            素データ: serde_json::from_slice(内容.バイト列()).map_err(メモのreadError)?,
        })
    }
}

pub(crate) struct 全体置換型のダミーのファイルの種類;

impl ファイルの種類 for 全体置換型のダミーのファイルの種類 {
    type 編集ファイル = メモ;

    fn 種類の名前(&self) -> ファイルの種類の名前 {
        ファイルの種類の名前::from定数(道具の種類)
    }

    fn 拡張子(&self) -> ファイルの拡張子 {
        拡張子
    }

    fn 新しい編集ファイル(&self) -> メモ {
        メモ {
            素データ: メモの素データ {
                題: "無題".to_string(), 本文: String::new()
            },
        }
    }

    fn 操作の名前(&self, _コマンド: &メモの置き換えのコマンド) -> 操作の名前 {
        操作の名前::from文字列("メモの置き換え")
    }
}

pub(crate) struct 全体置換型のダミーの道具;

impl 道具の通信の変換 for 全体置換型のダミーの道具 {
    type 編集ファイル = メモ;
    type 表示用の素データ = メモの素データ;
    type コマンドの素データ = メモの素データ;
    type コマンドの素データの変換Error = Infallible;

    fn 道具の種類の名前(&self) -> 道具の種類の名前 {
        全体置換型のダミーの道具の種類の名前
    }

    fn to表示用の素データ(&self, ファイル: &メモ) -> メモの素データ {
        ファイル.素データ.clone()
    }

    fn try_toコマンド(&self, 素データ: メモの素データ) -> Result<メモの置き換えのコマンド, Infallible> {
        Ok(メモの置き換えのコマンド(素データ))
    }
}
