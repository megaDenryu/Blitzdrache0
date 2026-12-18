//! @explain @purpose コマンド型のダミーの道具の準備。編集ファイルは整数Listであり、コマンドの素データは末尾へ足す整数1つである。取り消しは末尾を除く。
//! ゲートウェイのテストが、コマンド型の道具を HTTP で読み書きするための最小の道具である。Web の契約のクレートのテストの準備はクレートをまたいで使えないため、同じ形の最小のものをここに持つ。製品のコードには入らない。
#![allow(clippy::unwrap_used)]

use std::convert::Infallible;

use blitz_editor_core::{
    ファイルの拡張子, ファイルの種類, ファイルの種類の名前, 保存できるファイル, 保存の内容, 戻した結果, 操作の名前, 編集できるファイル, 読めなかった理由Kind, 読めなかった理由の判定, 適用した結果
};
use blitz_editor_web_core::{道具の種類の名前, 道具の通信の変換};

pub(crate) const 道具の種類: &str = "ダミーのコマンド型";
const コマンド型のダミーの道具の種類の名前: 道具の種類の名前 = 道具の種類の名前::new(道具の種類);

pub(crate) struct 数List {
    数list: Vec<i64>,
}

impl 編集できるファイル for 数List {
    type コマンド = i64;
    type 確認済みの書き換え = i64;
    type 取り消しの材料 = ();
    type 変更の範囲 = ();
    type コマンドの確認Error = Infallible;

    fn checkコマンド(&self, コマンド: &i64) -> Result<i64, Infallible> {
        Ok(*コマンド)
    }

    fn apply確認済みの書き換え(mut self, 書き換え: i64) -> 適用した結果<Self> {
        self.数list.push(書き換え);
        適用した結果::new(self, (), ())
    }

    fn apply取り消しの材料(mut self, _材料: ()) -> 戻した結果<Self> {
        self.数list.pop();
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

pub(crate) struct コマンド型のダミーのファイルの種類;

impl ファイルの種類 for コマンド型のダミーのファイルの種類 {
    type 編集ファイル = 数List;

    fn 種類の名前(&self) -> ファイルの種類の名前 {
        ファイルの種類の名前::from定数(道具の種類)
    }

    fn 拡張子(&self) -> ファイルの拡張子 {
        ファイルの拡張子::new("dummycmd")
    }

    fn 新しい編集ファイル(&self) -> 数List {
        数List { 数list: Vec::new() }
    }

    fn 操作の名前(&self, _コマンド: &i64) -> 操作の名前 {
        操作の名前::from文字列("数の追加")
    }
}

pub(crate) struct コマンド型のダミーの道具;

impl 道具の通信の変換 for コマンド型のダミーの道具 {
    type 編集ファイル = 数List;
    type 表示用の素データ = Vec<i64>;
    type コマンドの素データ = i64;
    type コマンドの素データの変換Error = Infallible;

    fn 道具の種類の名前(&self) -> 道具の種類の名前 {
        コマンド型のダミーの道具の種類の名前
    }

    fn to表示用の素データ(&self, ファイル: &数List) -> Vec<i64> {
        ファイル.数list.clone()
    }

    fn try_toコマンド(&self, 素データ: i64) -> Result<i64, Infallible> {
        Ok(素データ)
    }
}
