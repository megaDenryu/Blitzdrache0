//! 1つの道具の開いている編集ファイルを、道具の Web 口と組で持ち、型を消した編集ファイルとして見せる型。通信の形の変換は道具の Web 口へ、開く・適用・取り消し・やり直し・保存は層3の開いている編集ファイルへ渡す。

use std::sync::Arc;

use blitz_design::MEntity;
use blitz_editor_core::{編集できるファイル, 開いている編集ファイル};

use crate::型を消した編集ファイルdef::型を消した編集ファイル;
use crate::{編集ファイルの版の番号, 置き場からの相対パス, 要求の処理Error, 道具のWeb口, 道具の種類の名前, 開いている編集ファイルの識別子の番号};

// 道具の Web 口と、その道具の開いている編集ファイルと、置き場からの相対パスの組。
pub(crate) struct 道具の編集ファイル<口: 道具のWeb口> {
    口: Arc<口>,
    道具の種類の名前: 道具の種類の名前,
    保存先: 置き場からの相対パス,
    開いている編集ファイル: 開いている編集ファイル<口::編集ファイル>,
}

impl<口: 道具のWeb口> 道具の編集ファイル<口> {
    pub(crate) fn new(口: Arc<口>, 道具の種類の名前: 道具の種類の名前, 保存先: 置き場からの相対パス, 開いている編集ファイル: 開いている編集ファイル<口::編集ファイル>) -> Self {
        Self {
            口,
            道具の種類の名前,
            保存先,
            開いている編集ファイル,
        }
    }

    // 素データの列を全部道具のコマンドへ変換する。1つでも読めないか変換できなければ、その位置の失敗を返す。
    fn try_toコマンドの列(&self, コマンドの列: Vec<serde_json::Value>) -> Result<Vec<<口::編集ファイル as 編集できるファイル>::コマンド>, 要求の処理Error> {
        let mut 変換した列 = Vec::with_capacity(コマンドの列.len());
        for (位置, 値) in コマンドの列.into_iter().enumerate() {
            let 素データ = serde_json::from_value::<口::コマンドの素データ>(値).map_err(|誤り| 要求の処理Error::コマンドの素データを読めない { 位置, 説明: 誤り.to_string() })?;
            let コマンド = self.口.try_toコマンド(素データ).map_err(|誤り| 要求の処理Error::コマンドへ変換できない { 位置, 説明: 誤り.to_string() })?;
            変換した列.push(コマンド);
        }
        Ok(変換した列)
    }
}

impl<口: 道具のWeb口> 型を消した編集ファイル for 道具の編集ファイル<口> {
    fn 識別子(&self) -> 開いている編集ファイルの識別子の番号 {
        開いている編集ファイルの識別子の番号::from識別子(self.開いている編集ファイル.識別子())
    }

    fn 版(&self) -> 編集ファイルの版の番号 {
        編集ファイルの版の番号::from版(self.開いている編集ファイル.版())
    }

    fn 保存済みか(&self) -> bool {
        self.開いている編集ファイル.保存済みか()
    }

    fn 道具の種類の名前(&self) -> &道具の種類の名前 {
        &self.道具の種類の名前
    }

    fn 保存先(&self) -> &置き場からの相対パス {
        &self.保存先
    }

    fn try_表示用の素データ(&self) -> Result<serde_json::Value, 要求の処理Error> {
        serde_json::to_value(self.口.to表示用の素データ(self.開いている編集ファイル.ファイル())).map_err(|誤り| 要求の処理Error::表示用の素データを書けない { 説明: 誤り.to_string() })
    }

    fn try_applyコマンドの素データの列(&mut self, コマンドの列: Vec<serde_json::Value>) -> Result<(), 要求の処理Error> {
        let 変換した列 = self.try_toコマンドの列(コマンドの列)?;
        self.開いている編集ファイル
            .try_applyコマンドの列(変換した列)
            .map(|_| ())
            .map_err(|誤り| 要求の処理Error::コマンドを適用できない { 説明: 誤り.to_string() })
    }

    fn 取り消す(&mut self) -> bool {
        self.開いている編集ファイル.取り消す().is_some()
    }

    fn やり直す(&mut self) -> bool {
        self.開いている編集ファイル.やり直す().is_some()
    }

    fn try_保存する(&mut self) -> Result<(), 要求の処理Error> {
        self.開いている編集ファイル.try_保存する().map_err(要求の処理Error::保存できない)
    }
}
