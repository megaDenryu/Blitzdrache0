//! チャンクの高さの文書を変えるコマンド。筆の1回の動き(押してから離すまで)を、通過点の列を持つ1つのコマンドとして表す。
//! ブラウザ版の型契約の `造成筆致`(`crates/editor_server/src/resource/command/sculpt_stroke.rs`)と同じ形であり、最初の縦切りでは種別「盛る」だけを持つ。

use blitz_design::{Mコマンド, M不変データ, M状態遷移が受け取る命令};

use crate::盛る筆致;

/// 造成のコマンドとは、チャンクの高さの文書の高さ場を筆の1回の動きで変えるコマンドのことである。
#[derive(Debug, Clone, PartialEq)]
pub enum 造成のコマンド {
    /// 盛る筆致を適用する。
    盛る(盛る筆致),
}

impl M不変データ for 造成のコマンド {}
impl M状態遷移が受け取る命令 for 造成のコマンド {}
impl Mコマンド for 造成のコマンド {}
