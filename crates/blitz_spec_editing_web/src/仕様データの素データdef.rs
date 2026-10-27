//! 仕様データの素データ: 表示用の素データとコマンドの素データの、どちらにも使う通信の形。仕様シート素データの並びである。
//! コマンドの素データ1つが、置き換えのコマンド1つになる。仕様データとの変換は、道具のコアの公開の作り方と読み出しを使った型付きの写しであり、保存の形(版)を経由しない。
//! 形の検証は、素データを読むときの型(欄の有無と種類)が行う。写しは失敗しない。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第4段の実装の設計.md`「素データ(通信の形)」。

#[cfg(test)]
#[path = "仕様データの素データdef/足場tests.rs"]
mod 足場tests;

use blitz_spec_editing_core::仕様データ;
use serde::{Deserialize, Serialize};

use crate::仕様シート素データdef::仕様シート素データ;

/// 仕様データの素データとは、仕様シート素データの並びの通信の形のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 仕様データの素データ(Vec<仕様シート素データ>);

impl 仕様データの素データ {
    /// 仕様データから、表示用の素データを作る。
    pub fn from仕様データ(ファイル: &仕様データ) -> Self {
        Self(ファイル.シートlist().iter().map(仕様シート素データ::from仕様シート).collect())
    }

    /// 素データから仕様データを作る。
    pub fn into仕様データ(self) -> 仕様データ {
        仕様データ::new(self.0.into_iter().map(仕様シート素データ::into仕様シート).collect())
    }
}
