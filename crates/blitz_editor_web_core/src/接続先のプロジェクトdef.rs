//! 変更の通知の「接続した」が運ぶ、ブラウザがつながった先のエディターのプロジェクト。ブラウザは識別子で、前につながったプロジェクトと同じかを比べ、名前を題名に出す。
//!
//! 識別子は32桁の16進の小文字、名前は目印の名前である。層3の `プロジェクトの識別子` は serde を持たないため、通信では表記の文字列で運ぶ。
//! 参照: `_doc/設計/起動と複数プロジェクトの実装の設計.md`「判断4」。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::プロジェクトの見分け;
use serde::{Deserialize, Serialize};

/// 接続先のプロジェクトとは、ブラウザがつながったエディターのプロジェクトの、識別子(32桁の16進の小文字)と名前の組のことである。ブラウザは識別子が違えば別のプロジェクトのエディターとして扱う。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 接続先のプロジェクト {
    識別子: String,
    名前: String,
}

impl M不変Data for 接続先のプロジェクト {}
impl MValueObject for 接続先のプロジェクト {}

impl 接続先のプロジェクト {
    /// 層3のプロジェクトの見分けから、通信で運ぶ形を作る。
    pub fn fromプロジェクトの見分け(プロジェクトの見分け: &プロジェクトの見分け) -> Self {
        Self {
            識別子: プロジェクトの見分け.識別子().to表記(),
            名前: プロジェクトの見分け.名前().文字列().to_owned(),
        }
    }

    /// プロジェクトの識別子の表記(32桁の16進の小文字)。
    pub fn 識別子の表記(&self) -> &str {
        &self.識別子
    }

    /// プロジェクトの名前。
    pub fn 名前(&self) -> &str {
        &self.名前
    }
}
