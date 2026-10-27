//! 仕様データの素データ: 表示用の素データとコマンドの素データの、どちらにも使う通信の形。仕様シート素データの並びである。
//! コマンドの素データ1つが、置き換えのコマンド1つになる。仕様データとの変換は、保存の形と同じ JSON の配列の値を経由する。形の検証は、仕様データ側が行う。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第4段の実装の設計.md`「素データ(通信の形)」。

#[cfg(test)]
#[path = "仕様データの素データdef/足場tests.rs"]
mod 足場tests;

use blitz_spec_editing_core::仕様データ;
use serde::{Deserialize, Serialize};

use crate::仕様シート素データdef::仕様シート素データ;
use crate::仕様データの素データの変換errordef::仕様データの素データの変換Error;

/// 仕様データの素データとは、仕様シート素データの並びの通信の形のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 仕様データの素データ(Vec<仕様シート素データ>);

impl 仕様データの素データ {
    /// 仕様データから、表示用の素データを作る。仕様データと素データは同じ JSON の形であり、読み戻せないのは作りの誤りである。
    pub fn from仕様データ(ファイル: &仕様データ) -> Self {
        serde_json::from_value(ファイル.to値()).unwrap_or_else(|理由| panic!("仕様データの JSON の形が素データの形と同じという前提が破られた: {理由}"))
    }

    /// 素データを検証して仕様データへ変換する。形に合わなければ断る。
    pub fn try_into仕様データ(self) -> Result<仕様データ, 仕様データの素データの変換Error> {
        let 値 = serde_json::to_value(self).map_err(|理由| 仕様データの素データの変換Error::値へ写せない { 説明: 理由.to_string() })?;
        Ok(仕様データ::try_from値(値)?)
    }
}
