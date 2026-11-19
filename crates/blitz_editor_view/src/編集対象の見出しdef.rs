//! 編集対象の見出し: 道具の画面がツールバーの先頭へ出す、いま何を編集しているかの名前と、その大きさを言う文。
//!
//! ブラウザ版のチャンク編集のツールバーの「チャンク(x, z)」の名前と「チャンク: 256m」の文に当たる。名前と大きさの文は道具が決め、層4は見た目(`画面の装飾`)だけを決める。
//! 名前をツールバーと同じ行へ置くのは、名前を出すためだけに縦の幅を1行使わないためである(エディター制作の第7条の固定とスクロールの規律)。
//! 参照: `_doc/設計/ネイティブ版エディターの使い方.md`「2.1 区画」のツールバー。

use blitz_design::{MValueObject, M不変Data};
use sengen_egui::{ノード, 子, 文字表示, 横並び};

use crate::画面の装飾;

/// 編集対象の見出しとは、ツールバーの先頭へ出す編集対象の名前と、その大きさを言う文(大きさを言わない道具では無い)の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 編集対象の見出し {
    名前: String,
    大きさの文: Option<String>, // 大きさを言わない道具では無い
}

impl M不変Data for 編集対象の見出し {}
impl MValueObject for 編集対象の見出し {}

impl 編集対象の見出し {
    /// 大きさの文を持たない、名前だけの値を作る。
    pub fn from名前(名前: impl Into<String>) -> Self {
        Self { 名前: 名前.into(), 大きさの文: None }
    }

    /// with大きさの文を返す。
    #[must_use]
    pub fn with大きさの文(&self, 文: impl Into<String>) -> Self {
        Self {
            大きさの文: Some(文.into()), ..self.clone()
        }
    }

    /// 編集対象の名前。
    pub fn 名前(&self) -> &str {
        &self.名前
    }

    /// 大きさの文。大きさを言わない道具では無い。
    pub fn 大きさの文(&self) -> Option<&str> {
        self.大きさの文.as_deref()
    }

    /// ツールバーの先頭へ置く木。名前の後ろに、枠で囲んだ大きさの文を並べる。
    pub(crate) fn 木を組む<操作: Clone + 'static>(&self) -> ノード<操作> {
        let 名前 = 文字表示(self.名前.clone()).装飾(画面の装飾::編集対象の名前の文字);
        match &self.大きさの文 {
            None => 名前.into(),
            Some(文) => {
                let 大きさの表示 = 横並び(子![文字表示(文.clone()).装飾(画面の装飾::大きさの表示の文字)]).装飾(画面の装飾::大きさの表示の外枠);
                横並び(子![名前, 大きさの表示]).into()
            }
        }
    }
}
