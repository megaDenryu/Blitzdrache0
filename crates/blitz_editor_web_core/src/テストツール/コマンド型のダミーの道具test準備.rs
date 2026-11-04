//! コマンド型のダミーの道具の準備。編集ファイルは整数の並びであり、道具のコマンド(末尾へ足す・位置の値を書き換える)と取り消しの材料を道具のコアが持つ。
//! 道具の通信の変換の trait と層3の文書の種類の形が、コマンド型の道具で実装できることを確かめるための最小の道具である。製品のコードには入らない。
#![allow(clippy::unwrap_used)]

use blitz_editor_core::{ファイルの拡張子, 保存できるファイル, 保存の内容, 戻した結果, 操作の名前, 文書の種類, 文書の種類の名前, 編集できるファイル, 適用した結果};
use serde::Deserialize;

use crate::{道具の種類の名前, 道具の通信の変換};

pub(crate) const 拡張子: ファイルの拡張子 = ファイルの拡張子::new("dummycmd");
const コマンド型のダミーの道具の種類の語: &str = "ダミーのコマンド型";
pub(crate) const コマンド型のダミーの道具の種類の名前: 道具の種類の名前 = 道具の種類の名前::new(コマンド型のダミーの道具の種類の語);

pub(crate) struct 数の並び {
    数list: Vec<i64>,
}

#[derive(Clone)]
pub(crate) enum 数の並びのコマンド {
    末尾へ足す(i64),
    書き換える { 位置: usize, 値: i64 },
}

pub(crate) enum 数の並びの戻し {
    末尾を除く,
    元の値へ戻す { 位置: usize, 値: i64 },
}

#[derive(Debug, thiserror::Error)]
#[error("位置 {0} は並びの外にある")]
pub(crate) struct 数の並びのコマンドの確認Error(usize);

impl 編集できるファイル for 数の並び {
    type コマンド = 数の並びのコマンド;
    type 確かめた適用 = 数の並びのコマンド;
    type 取り消しの材料 = 数の並びの戻し;
    type 変更の範囲 = ();
    type コマンドの確認Error = 数の並びのコマンドの確認Error;

    fn checkコマンド(&self, コマンド: &数の並びのコマンド) -> Result<数の並びのコマンド, 数の並びのコマンドの確認Error> {
        match コマンド {
            数の並びのコマンド::書き換える { 位置, .. } if *位置 >= self.数list.len() => Err(数の並びのコマンドの確認Error(*位置)),
            _ => Ok(コマンド.clone()),
        }
    }

    fn apply確かめた適用(mut self, 確かめた適用: 数の並びのコマンド) -> 適用した結果<Self> {
        match 確かめた適用 {
            数の並びのコマンド::末尾へ足す(値) => {
                self.数list.push(値);
                適用した結果::new(self, 数の並びの戻し::末尾を除く, ())
            }
            数の並びのコマンド::書き換える { 位置, 値 } => {
                let 元の値 = std::mem::replace(&mut self.数list[位置], 値);
                適用した結果::new(self, 数の並びの戻し::元の値へ戻す { 位置, 値: 元の値 }, ())
            }
        }
    }

    fn 取り消しの材料で戻す(mut self, 材料: 数の並びの戻し) -> 戻した結果<Self> {
        match 材料 {
            数の並びの戻し::末尾を除く => self.数list.truncate(self.数list.len().saturating_sub(1)),
            数の並びの戻し::元の値へ戻す { 位置, 値 } => self.数list[位置] = 値,
        }
        戻した結果::new(self, ())
    }
}

impl 保存できるファイル for 数の並び {
    type 保存の内容の読み込みError = serde_json::Error;

    fn to保存の内容(&self) -> 保存の内容 {
        保存の内容::new(serde_json::to_vec(&self.数list).unwrap())
    }

    fn try_from保存の内容(内容: &保存の内容) -> Result<Self, serde_json::Error> {
        serde_json::from_slice(内容.バイト列()).map(|数list| Self { 数list })
    }
}

#[derive(Deserialize)]
#[serde(tag = "種類")]
pub(crate) enum 数の並びのコマンドの素データ {
    末尾へ足す { 値: i64 },
    書き換える { 位置: usize, 値: i64 },
}

#[derive(Debug, thiserror::Error)]
#[error("値 {0} は絶対値が 1000000 を超える")]
pub(crate) struct 数の並びのコマンドの素データの変換Error(i64);

pub(crate) struct コマンド型のダミーの文書の種類;

impl 文書の種類 for コマンド型のダミーの文書の種類 {
    type 編集ファイル = 数の並び;

    fn 種類の名前(&self) -> 文書の種類の名前 {
        文書の種類の名前::from定数(コマンド型のダミーの道具の種類の語)
    }

    fn 拡張子(&self) -> ファイルの拡張子 {
        拡張子
    }

    fn 新しい編集ファイル(&self) -> 数の並び {
        数の並び { 数list: Vec::new() }
    }

    fn 操作の名前(&self, _コマンド: &数の並びのコマンド) -> 操作の名前 {
        操作の名前::from文字列("数の並びの操作")
    }
}

pub(crate) struct コマンド型のダミーの道具;

impl 道具の通信の変換 for コマンド型のダミーの道具 {
    type 編集ファイル = 数の並び;
    type 表示用の素データ = Vec<i64>;
    type コマンドの素データ = 数の並びのコマンドの素データ;
    type コマンドの素データの変換Error = 数の並びのコマンドの素データの変換Error;

    fn 道具の種類の名前(&self) -> 道具の種類の名前 {
        コマンド型のダミーの道具の種類の名前
    }

    fn to表示用の素データ(&self, ファイル: &数の並び) -> Vec<i64> {
        ファイル.数list.clone()
    }

    fn try_toコマンド(&self, 素データ: 数の並びのコマンドの素データ) -> Result<数の並びのコマンド, 数の並びのコマンドの素データの変換Error> {
        let (コマンド, 値) = match 素データ {
            数の並びのコマンドの素データ::末尾へ足す { 値 } => (数の並びのコマンド::末尾へ足す(値), 値),
            数の並びのコマンドの素データ::書き換える { 位置, 値 } => (数の並びのコマンド::書き換える { 位置, 値 }, 値),
        };
        if 値.unsigned_abs() > 1_000_000 {
            return Err(数の並びのコマンドの素データの変換Error(値));
        }
        Ok(コマンド)
    }
}
