//! @rejected @explain @see 命題の集合(Issue #173。層5)。
//!
//! **型の名前を `仕様` にしない。** Issue #171 の2026-09-20のオーナー裁定が「仕様は実行時のデータの種類ではない」と定めている。
//! 「仕様とは、アプリケーションが満たすべき命題の集合のことである」という定義は設計書の側が持ち、
//! この型はその集合そのものを表す。
//! 参照: `_doc/設計/設計オントロジー.md` 第8節。

#[path = "specification/命題名def.rs"]
mod 命題名def;

pub use 命題名def::命題名;

use super::evidence::{反例, 未決定の理由, 検証結果};
use super::proposition::命題;
use super::verifier::命題の検証器;

/// @explain @purpose 名前を付けた命題1件。名前を持つのは、集計の報告がどの命題が反証されたかを名前で指すためである。
pub struct 名前付きの命題 {
    名前: 命題名,
    命題: 命題,
}

pub struct 命題の集合 {
    名前: 命題名,
    命題一覧: Vec<名前付きの命題>,
}

/// @explain @purpose 命題の集合を全件検証した結果の数え上げ。反証済みと未決定は名前と一緒に残す。
///
/// 反証済みと未決定の件数をフィールドに持たず一覧の長さから答えるのは、一覧へ積んだ件と数えた件が食い違う状態を作れなくするためである。
pub struct 検証の集計 {
    証明済みの件数: usize,
    反証済みの一覧: Vec<(命題名, 反例)>,
    未決定の一覧: Vec<(命題名, 未決定の理由)>,
}

impl 名前付きの命題 {
    pub fn new(名前: 命題名, 命題: 命題) -> Self {
        Self { 名前, 命題 }
    }

    pub fn 名前(&self) -> &命題名 {
        &self.名前
    }

    pub fn 命題(&self) -> &命題 {
        &self.命題
    }
}

impl 命題の集合 {
    pub fn new(名前: 命題名, 命題一覧: Vec<名前付きの命題>) -> Self {
        Self { 名前, 命題一覧 }
    }

    pub fn 名前(&self) -> &命題名 {
        &self.名前
    }

    pub fn 命題一覧(&self) -> &[名前付きの命題] {
        &self.命題一覧
    }

    /// @explain @contract 全件を検証し、結果ごとに数える。未決定を反証済みへ混ぜない。
    pub fn check全件(&self, 検証器: &dyn 命題の検証器) -> 検証の集計 {
        let mut 集計 = 検証の集計::empty();
        for 名前付き in &self.命題一覧 {
            集計.結果を数える(名前付き.名前(), 検証器.check命題(名前付き.命題()));
        }
        集計
    }
}

impl 検証の集計 {
    fn empty() -> Self {
        Self {
            証明済みの件数: 0,
            反証済みの一覧: Vec::new(),
            未決定の一覧: Vec::new(),
        }
    }

    fn 結果を数える(&mut self, 名前: &命題名, 結果: 検証結果) {
        match 結果 {
            検証結果::証明済み(_) => self.証明済みの件数 += 1,
            検証結果::反証済み(反例) => self.反証済みの一覧.push((名前.clone(), 反例)),
            検証結果::未決定(理由) => self.未決定の一覧.push((名前.clone(), 理由)),
        }
    }

    pub fn 証明済みの件数(&self) -> usize {
        self.証明済みの件数
    }

    pub fn 反証済みの件数(&self) -> usize {
        self.反証済みの一覧.len()
    }

    pub fn 未決定の件数(&self) -> usize {
        self.未決定の一覧.len()
    }

    /// @explain @purpose 反証済みの命題の名前と反例の対。どの命題が破れたかを名前で指すために持つ。
    pub fn 反証済みの一覧(&self) -> &[(命題名, 反例)] {
        &self.反証済みの一覧
    }

    /// @explain @purpose 未決定の命題の名前と理由の対。件数だけでは読み手が何を解けなかったのかを追えないため、反証済みと対称に持つ。
    pub fn 未決定の一覧(&self) -> &[(命題名, 未決定の理由)] {
        &self.未決定の一覧
    }

    pub fn 表記(&self) -> String {
        format!("証明済み{}件・反証済み{}件・未決定{}件", self.証明済みの件数, self.反証済みの件数(), self.未決定の件数())
    }
}
