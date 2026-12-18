//! @explain @purpose コマンド型のダミーの道具の準備。編集ファイルは整数List(`数listtest準備`)であり、このファイルは、その道具の通信の変換と層3のファイルの種類を持つ。
//! 道具の通信の変換の trait と層3のファイルの種類の形が、コマンド型の道具で実装できるかを確認するための最小の道具である。製品のコードには入らない。
#![allow(clippy::unwrap_used)]

use blitz_editor_core::{ファイルの拡張子, ファイルの種類, ファイルの種類の名前, 操作の名前};
use serde::Deserialize;

use super::数listtest準備::{数List, 数Listのコマンド};
use crate::{道具の種類の名前, 道具の通信の変換};

pub(crate) const 拡張子: ファイルの拡張子 = ファイルの拡張子::new("dummycmd");
const コマンド型のダミーの道具の種類の語: &str = "ダミーのコマンド型";
pub(crate) const コマンド型のダミーの道具の種類の名前: 道具の種類の名前 = 道具の種類の名前::new(コマンド型のダミーの道具の種類の語);

#[derive(Deserialize)]
#[serde(tag = "種類")]
pub(crate) enum 数Listのコマンドの素データ {
    末尾へ足す { 値: i64 },
    書き換える { 位置: usize, 値: i64 },
}

#[derive(Debug, thiserror::Error)]
#[error("値 {0} は絶対値が 1000000 を超える")]
pub(crate) struct 数Listのコマンドの素データの変換Error(i64);

pub(crate) struct コマンド型のダミーのファイルの種類;

impl ファイルの種類 for コマンド型のダミーのファイルの種類 {
    type 編集ファイル = 数List;

    fn 種類の名前(&self) -> ファイルの種類の名前 {
        ファイルの種類の名前::from定数(コマンド型のダミーの道具の種類の語)
    }

    fn 拡張子(&self) -> ファイルの拡張子 {
        拡張子
    }

    fn 新しい編集ファイル(&self) -> 数List {
        数List::default()
    }

    fn 操作の名前(&self, _コマンド: &数Listのコマンド) -> 操作の名前 {
        操作の名前::from文字列("数Listの操作")
    }
}

pub(crate) struct コマンド型のダミーの道具;

impl 道具の通信の変換 for コマンド型のダミーの道具 {
    type 編集ファイル = 数List;
    type 表示用の素データ = Vec<i64>;
    type コマンドの素データ = 数Listのコマンドの素データ;
    type コマンドの素データの変換Error = 数Listのコマンドの素データの変換Error;

    fn 道具の種類の名前(&self) -> 道具の種類の名前 {
        コマンド型のダミーの道具の種類の名前
    }

    fn to表示用の素データ(&self, ファイル: &数List) -> Vec<i64> {
        ファイル.数list().to_vec()
    }

    fn try_toコマンド(&self, 素データ: 数Listのコマンドの素データ) -> Result<数Listのコマンド, 数Listのコマンドの素データの変換Error> {
        let (コマンド, 値) = match 素データ {
            数Listのコマンドの素データ::末尾へ足す { 値 } => (数Listのコマンド::末尾へ足す(値), 値),
            数Listのコマンドの素データ::書き換える { 位置, 値 } => (数Listのコマンド::書き換える { 位置, 値 }, 値),
        };
        if 値.unsigned_abs() > 1_000_000 {
            return Err(数Listのコマンドの素データの変換Error(値));
        }
        Ok(コマンド)
    }
}
