//! @explain @coupled チャンク構造の型契約。`GET|PUT /api/チャンク/{x}/{z}/構造`が読み書きするJSONの正本であり、
//! 散布の設定・散布の個体一覧を1つの直列化単位へ束ねる(高さ格子・材質重みは別口のバイナリ資源)。
//!
//! 散布の個体一覧が設定と並んで載るのは、ポアソンディスクの計算の正本がブラウザ側の編集モデルにあり、
//! 編集サーバーとアセットコンパイラがその計算を持たないためである。編集モデルが確定させた個体の列を
//! そのまま保存し、書き出しがエディターチャンクソースへ写す。
//!
//! 見下ろし図の下書きが併存して載るのは、下書きが高さ格子と材質重みの正本を生成するための入力であり、
//! 正本のバイナリ資源を変えずにチャンクへ紐づけて保存するためである(参照: `_doc/設計/見下ろし図による地形編集.md`「判断1」)。

use serde::{Deserialize, Serialize};

use super::散布の個体def::散布の個体;
use super::散布の設定def::散布の設定;
use super::検証error::資源の確認Error;
use super::見下ろし図の下書きdef::見下ろし図の下書き;

/// @proof @purpose チャンク構造とは、1チャンクの散布の設定・散布の個体一覧・見下ろし図の下書きをまとめた、
/// `チャンク/{x}/{z}/構造`のJSON1本ぶんの内容のことである。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(deny_unknown_fields)]
pub struct チャンク構造 {
    pub 散布: 散布の設定,
    pub 散布の個体一覧: Vec<散布の個体>,
    pub 見下ろし図の下書き: 見下ろし図の下書き,
}

impl チャンク構造 {
    pub fn check(&self) -> Result<(), 資源の確認Error> {
        self.散布.check()?;
        for 個体 in &self.散布の個体一覧 {
            個体.check()?;
        }
        self.見下ろし図の下書き.check()?;
        Ok(())
    }
}
