//! @explain @coupled @see マテリアル台帳の型契約。`GET|PUT /api/マテリアル台帳`が読み書きするJSONの正本であり、
//! マテリアル定義の一覧と、地表材質4層それぞれの参照先(層割当)を1本の直列化単位へ束ねる
//! (世界単位で1つ。参照: `_doc/設計/ゲーム開発用エディター基盤.md`「判断9」)。

use serde::{Deserialize, Serialize};

use super::マテリアル定義def::マテリアル定義;
use super::層割当def::層割当;
use super::検証error::資源の確認Error;

/// @proof マテリアル台帳とは、エディターが持つマテリアル定義の一覧と、地表材質4層それぞれの
/// エンジン材質名への割当を束ねた、`マテリアル台帳`のJSON1本ぶんの内容のことである。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct マテリアル台帳 {
    pub マテリアル一覧: Vec<マテリアル定義>,
    pub 層割当: 層割当,
}

impl マテリアル台帳 {
    pub fn check(&self) -> Result<(), 資源の確認Error> {
        let 登録済み材質名一覧 = self.check登録済み材質名一覧()?;
        for 参照先 in self.層割当.参照する材質名一覧() {
            if !登録済み材質名一覧.contains(&参照先) {
                return Err(資源の確認Error::参照先が存在しない {
                    フィールド名: "マテリアル台帳.層割当",
                    値: 参照先.to_string(),
                });
            }
        }
        Ok(())
    }

    /// @explain @contract 一覧の各件を検査しつつ、材質名の重複が無いことを確認して材質名一覧を返す。
    fn check登録済み材質名一覧(&self) -> Result<Vec<&str>, 資源の確認Error> {
        let mut 材質名一覧: Vec<&str> = Vec::new();
        for マテリアル in &self.マテリアル一覧 {
            マテリアル.check()?;
            if 材質名一覧.contains(&マテリアル.エンジン材質名.as_str()) {
                return Err(資源の確認Error::名前が重複している {
                    フィールド名: "マテリアル台帳.マテリアル一覧.エンジン材質名",
                    値: マテリアル.エンジン材質名.clone(),
                });
            }
            材質名一覧.push(&マテリアル.エンジン材質名);
        }
        Ok(材質名一覧)
    }
}
