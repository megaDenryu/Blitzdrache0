//! チャンクの高さの文書を変えるコマンド。筆の1回の動き(押してから離すまで)を、通過点の列を持つ1つのコマンドとして表す。
//! ブラウザ版の型契約の `造成筆致`(`crates/editor_server/src/resource/command/sculpt_stroke.rs`)と同じ形であり、最初の縦切りでは種別「盛る」だけを持つ。

use blitz_design::{Mコマンド, M不変データ, M値オブジェクト, M状態遷移が受け取る命令};

use crate::{盛る筆, 筆の通過点};

/// 盛る筆致とは、盛る筆と、筆の1回の動きで筆の中心が通った通過点の列(1つ以上)の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 盛る筆致 {
    筆: 盛る筆,
    通過点の列: Vec<筆の通過点>,
}

impl M不変データ for 盛る筆致 {}
impl M値オブジェクト for 盛る筆致 {}

impl 盛る筆致 {
    /// 通過点が1つ以上あることを確かめて盛る筆致を作る。
    pub fn 生成する(筆: 盛る筆, 通過点の列: Vec<筆の通過点>) -> Result<Self, 盛る筆致の失敗> {
        if 通過点の列.is_empty() {
            return Err(盛る筆致の失敗::通過点が1つも無い);
        }
        Ok(Self { 筆, 通過点の列 })
    }

    /// 盛る筆。
    pub fn 筆(&self) -> &盛る筆 {
        &self.筆
    }

    /// 筆の中心が通った順の通過点の列。
    pub fn 通過点の列(&self) -> &[筆の通過点] {
        &self.通過点の列
    }
}

/// 盛る筆致の失敗とは、渡した通過点の列が盛る筆致として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 盛る筆致の失敗 {
    /// 通過点が1つも無い筆致は、何も変えない操作を履歴へ積む。
    #[error("盛る筆致の通過点が1つも無い")]
    通過点が1つも無い,
}

impl M不変データ for 盛る筆致の失敗 {}
impl M値オブジェクト for 盛る筆致の失敗 {}

/// 造成のコマンドとは、チャンクの高さの文書の高さ場を筆の1回の動きで変えるコマンドのことである。
#[derive(Debug, Clone, PartialEq)]
pub enum 造成のコマンド {
    /// 盛る筆致を適用する。
    盛る(盛る筆致),
}

impl M不変データ for 造成のコマンド {}
impl M状態遷移が受け取る命令 for 造成のコマンド {}
impl Mコマンド for 造成のコマンド {}
