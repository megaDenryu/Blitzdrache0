//! @purpose @contract @see エンジンのバージョン: プロジェクトが `engine/` のサブモジュールで指すエンジンのコミットと、そのコミットまでの main の first-parent のコミットの数で表した番号の組。
//! 指定の正本は git のサブモジュールの指す先(gitlink)だけであり、目印にも別の番号にも写さない。番号は保存せず、読むたびに git から出す。
//! 参照: `_doc/設計/プロジェクトとエンジンのバージョンの設計.md`。
#[path = "エンジンのバージョンdef/gitのコマンドdef.rs"]
mod gitのコマンドdef;
#[path = "エンジンのバージョンdef/エンジンのコミットdef.rs"]
mod エンジンのコミットdef;
#[path = "エンジンのバージョンdef/エンジンのバージョンのread_error.rs"]
mod エンジンのバージョンのread_error;
#[path = "エンジンのバージョンdef/エンジンのバージョンを読んだ結果def.rs"]
mod エンジンのバージョンを読んだ結果def;
#[path = "エンジンのバージョンdef/エンジンの新しさkind.rs"]
mod エンジンの新しさkind;
#[path = "エンジンのバージョンdef/最新のエンジンdef.rs"]
mod 最新のエンジンdef;

use blitz_design::{MValueObject, M不変Data};

pub(crate) use gitのコマンドdef::{gitのコマンド, gitの標準出力のreadError};
pub(crate) use エンジンのコミットdef::{エンジンのコミット, エンジンのコミットの生成Error};
pub(crate) use エンジンのバージョンのread_error::エンジンのバージョンのreadError;
pub(crate) use エンジンのバージョンを読んだ結果def::{エンジンのバージョンを読んだ結果, 取り出したエンジンKind, 最新を取りに行くかKind};
pub(crate) use エンジンの新しさkind::エンジンの新しさKind;
pub(crate) use 最新のエンジンdef::{最新のエンジン, 最新の確かめ方Kind};

/// @explain エンジンのバージョンの番号とは、エンジンのコミットから main の first-parent をたどったコミットの数(`git rev-list --count --first-parent <コミット>`)のことである。大きいほど新しい。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct エンジンのバージョンの番号(u32);
impl M不変Data for エンジンのバージョンの番号 {}
impl MValueObject for エンジンのバージョンの番号 {}
impl エンジンのバージョンの番号 {
    pub(crate) fn fromコミットの数(数: u32) -> Self {
        Self(数)
    }
    pub(crate) fn コミットの数(self) -> u32 {
        self.0
    }
    /// @explain 自分より新しい番号との差。新しい側が自分より小さいときは0を返す。
    pub(crate) fn calc新しい番号との差(self, 新しい番号: Self) -> u32 {
        新しい番号.0.saturating_sub(self.0)
    }
}

/// @explain エンジンのバージョンとは、エンジンのコミットと、そのコミットの番号の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct エンジンのバージョン {
    コミット: エンジンのコミット,
    番号: エンジンのバージョンの番号,
}
impl M不変Data for エンジンのバージョン {}
impl MValueObject for エンジンのバージョン {}
impl エンジンのバージョン {
    pub(crate) fn fromコミットと番号(コミット: エンジンのコミット, 番号: エンジンのバージョンの番号) -> Self {
        Self { コミット, 番号 }
    }
    pub(crate) fn コミット(&self) -> &エンジンのコミット {
        &self.コミット
    }
    pub(crate) fn 番号(&self) -> エンジンのバージョンの番号 {
        self.番号
    }
}
