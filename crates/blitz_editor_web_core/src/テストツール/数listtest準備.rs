//! @explain コマンド型のダミーの道具のコアの準備。編集ファイルは整数Listであり、道具のコマンド(末尾へ足す・位置の値を書き換える)と取り消しの材料と保存の形を持つ。
//! 層5の道具のコアに当たる部分であり、道具の通信の変換と層3のファイルの種類は持たない(コマンド型のダミーの道具の準備が、この編集ファイルを使って持つ)。製品のコードには入らない。
#![allow(clippy::unwrap_used)]

use blitz_editor_core::{保存できるファイル, 保存の内容, 戻した結果, 編集できるファイル, 読めなかった理由Kind, 読めなかった理由の判定, 適用した結果};

#[derive(Default)]
pub(crate) struct 数List {
    数list: Vec<i64>,
}

impl 数List {
    pub(crate) fn 数list(&self) -> &[i64] {
        &self.数list
    }
}

#[derive(Clone)]
pub(crate) enum 数Listのコマンド {
    末尾へ足す(i64),
    書き換える { 位置: usize, 値: i64 },
}

pub(crate) enum 数Listの戻し {
    末尾を除く,
    元の値へ戻す { 位置: usize, 値: i64 },
}

#[derive(Debug, thiserror::Error)]
#[error("位置 {0} は範囲の外にある")]
pub(crate) struct 数Listのコマンドの確認Error(usize);

impl 編集できるファイル for 数List {
    type コマンド = 数Listのコマンド;
    type 確認済みの書き換え = 数Listのコマンド;
    type 取り消しの材料 = 数Listの戻し;
    type 変更の範囲 = ();
    type コマンドの確認Error = 数Listのコマンドの確認Error;

    fn checkコマンド(&self, コマンド: &数Listのコマンド) -> Result<数Listのコマンド, 数Listのコマンドの確認Error> {
        match コマンド {
            数Listのコマンド::書き換える { 位置, .. } if *位置 >= self.数list.len() => Err(数Listのコマンドの確認Error(*位置)),
            _ => Ok(コマンド.clone()),
        }
    }

    fn apply確認済みの書き換え(mut self, 書き換え: 数Listのコマンド) -> 適用した結果<Self> {
        match 書き換え {
            数Listのコマンド::末尾へ足す(値) => {
                self.数list.push(値);
                適用した結果::new(self, 数Listの戻し::末尾を除く, ())
            }
            数Listのコマンド::書き換える { 位置, 値 } => {
                let 元の値 = std::mem::replace(&mut self.数list[位置], 値);
                適用した結果::new(self, 数Listの戻し::元の値へ戻す { 位置, 値: 元の値 }, ())
            }
        }
    }

    fn apply取り消しの材料(mut self, 材料: 数Listの戻し) -> 戻した結果<Self> {
        match 材料 {
            数Listの戻し::末尾を除く => self.数list.truncate(self.数list.len().saturating_sub(1)),
            数Listの戻し::元の値へ戻す { 位置, 値 } => self.数list[位置] = 値,
        }
        戻した結果::fromファイルと変更の範囲(self, ())
    }
}

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub(crate) struct 数ListのreadError(serde_json::Error);

impl 読めなかった理由の判定 for 数ListのreadError {
    fn to読めなかった理由kind(&self) -> 読めなかった理由Kind {
        読めなかった理由Kind::内容破損
    }
}

impl 保存できるファイル for 数List {
    type 保存の内容のreadError = 数ListのreadError;
    type 使い回す符号化結果 = ();

    fn to保存の内容(&self) -> 保存の内容 {
        保存の内容::new(serde_json::to_vec(&self.数list).unwrap())
    }

    fn try_from保存の内容(内容: &保存の内容) -> Result<Self, 数ListのreadError> {
        serde_json::from_slice(内容.バイト列()).map(|数list| Self { 数list }).map_err(数ListのreadError)
    }
}
