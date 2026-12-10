//! 人物のプロフィールの素データ: 人物定義のプロフィールの通信の形。

use blitz_person_editing_core::人物のプロフィール;
use serde::Serialize;

use crate::動機の素データdef::動機の素データ;

/// 人物のプロフィールの素データとは、ブラウザへ送る、人物の設定・口調・動機・劇薬の種(どれも書いていなければ null)のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 人物のプロフィールの素データ {
    設定: Option<String>,
    口調: Option<String>,
    動機: Option<動機の素データ>,
    劇薬の種: Option<String>,
}

impl 人物のプロフィールの素データ {
    pub(crate) fn fromプロフィール(プロフィール: &人物のプロフィール) -> Self {
        Self {
            設定: プロフィール.設定().map(|設定| 設定.文字列().to_string()),
            口調: プロフィール.口調().map(|口調| 口調.文字列().to_string()),
            動機: プロフィール.動機().map(動機の素データ::from動機),
            劇薬の種: プロフィール.劇薬の種().map(|劇薬の種| 劇薬の種.文字列().to_string()),
        }
    }
}
