//! お知らせ: エディターがシーンビューの上の縁のお知らせ欄で利用者へ知らせる、操作の失敗か完了の1件。
//!
//! 出した時刻を持つのは、完了のお知らせを消す時刻を決めるためである。時刻は呼び出し側が渡し、この型は時計を読まない。
//! 失敗のお知らせが時間で消えないのは、ブラウザ版のお知らせ欄と同じく、利用者が理由とファイルの場所を読み終える前に消さないためである。
//! 参照: `_doc/設計/ネイティブ版エディターの使い方.md`「6.5 お知らせ欄」。

use std::time::{Duration, Instant};

use blitz_design::{MValueObject, M不変Data};

/// 完了のお知らせを出しておく長さ。SengenEgui の一定時間で消える通知の既定の長さと同じである。
const 完了のお知らせを出しておく長さ: Duration = Duration::from_secs(3);

/// お知らせの種類とは、お知らせが操作の失敗を知らせるか、操作の完了を知らせるかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum お知らせKind {
    /// 操作が失敗した。次のお知らせか、ファイルを変えた操作が消すまで残る。
    失敗,
    /// 操作が済んだ。出してから決まった長さが過ぎると消える。
    完了,
}

impl M不変Data for お知らせKind {}
impl MValueObject for お知らせKind {}

/// お知らせとは、種類と、利用者へ見せる文と、出した時刻の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct お知らせ {
    種類: お知らせKind,
    文: String,
    出した時刻: Instant,
}

impl M不変Data for お知らせ {}
impl MValueObject for お知らせ {}

impl お知らせ {
    /// 操作が失敗したことを、理由の文で今の時刻に知らせるお知らせ。
    pub fn 失敗を知らせる(文: impl Into<String>, 今: Instant) -> Self {
        Self {
            種類: お知らせKind::失敗,
            文: 文.into(),
            出した時刻: 今,
        }
    }

    /// 操作が済んだことを、今の時刻に知らせるお知らせ。
    pub fn 完了を知らせる(文: impl Into<String>, 今: Instant) -> Self {
        Self {
            種類: お知らせKind::完了,
            文: 文.into(),
            出した時刻: 今,
        }
    }

    /// このお知らせの文の後ろに、別のお知らせの文を「 / 」でつないだ、同じ種類の1件のお知らせ。お知らせ欄が1件しか持たないために、起動のときに続けて出た失敗を1件へまとめるときに使う。出した時刻は、このお知らせのままである。
    #[must_use]
    pub fn 文を足したお知らせ(&self, 足す文: &str) -> Self {
        Self {
            種類: self.種類,
            文: format!("{} / {}", self.文, 足す文),
            出した時刻: self.出した時刻,
        }
    }

    /// 失敗か完了か。
    pub fn 種類(&self) -> お知らせKind {
        self.種類
    }

    /// 利用者へ見せる文。
    pub fn 文(&self) -> &str {
        &self.文
    }

    /// このお知らせが消える時刻。失敗のお知らせは時間では消えないため無い。
    pub fn 消える時刻(&self) -> Option<Instant> {
        match self.種類 {
            お知らせKind::失敗 => None,
            お知らせKind::完了 => self.出した時刻.checked_add(完了のお知らせを出しておく長さ),
        }
    }
}
