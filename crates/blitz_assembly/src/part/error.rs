//! @purpose @rejected カタログの組み上げの失敗。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! 対の相手の不足を1件ずつでなく一覧で持つのは、このエラーの読み手が部品を作るBlender側の作者であり、
//! 1件直して再実行するたびに次の1件が出る形だと、直しの往復がカタログの件数だけ要るためである。

use std::fmt;

use thiserror::Error;

use crate::joint::{接合点名, 接合種別};

use super::部品の識別子::部品ID;

/// @explain 噛み合う相手がカタログに無い接合点1件。どの部品のどの接合点が、どの種別の相手を探して見つからなかったかを持つ。
#[derive(Debug, Clone, PartialEq)]
pub struct 対の不足 {
    pub 部品の識別子: 部品ID,
    pub 接合点の名前: 接合点名,
    pub 種別: 接合種別,
}

impl fmt::Display for 対の不足 {
    fn fmt(&self, 出力: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            出力,
            "{}の接合点「{}」が{}を宣言しているが、噛み合う{}がカタログのどの部品にも1件も無い",
            self.部品の識別子,
            self.接合点の名前,
            self.種別,
            self.種別.噛み合う相手の文字列()
        )
    }
}

#[derive(Debug, Clone, PartialEq, Error)]
pub enum 部品カタログの生成Error {
    #[error("部品IDが空である")]
    部品IDが空,

    #[error("部品IDが重なっている: {部品の識別子}")]
    部品IDが重複している { 部品の識別子: 部品ID },

    #[error("噛み合う相手がカタログに無い接合点が{}件ある\n{}", .不足一覧.len(), to不足一覧の文字列(.不足一覧))]
    噛み合う相手がカタログに無い { 不足一覧: Vec<対の不足> },

    #[error("境界箱の最小が最大を超えている(軸{軸})")]
    境界箱の最小が最大を超える { 軸: usize },

    #[error("配置で写した箱が静的物理形状として成り立たない: {0}")]
    静的物理形状として成り立たない(#[from] blitz_engine::静的物理形状::静的物理形状の生成Error),
}

fn to不足一覧の文字列(不足一覧: &[対の不足]) -> String {
    不足一覧.iter().map(|不足| format!("  {不足}")).collect::<Vec<String>>().join("\n")
}
