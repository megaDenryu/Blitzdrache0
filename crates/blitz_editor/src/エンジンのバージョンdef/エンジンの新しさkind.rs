//! @purpose @contract エンジンの新しさの区分と、その判定。git を呼ばず、読んだ事実だけから決める純粋な判定である。
//! 「最新でない」と「新しいバージョンへ進めるには追従の直しが要る」は、同じ判定の2つの出し方である。開発中は保存の形の開発バージョンをほぼ毎回上げ、移行を書かないので、遅れたプロジェクトは進めれば必ず直しが要るためである。

use super::{エンジンのバージョン, エンジンのバージョンの番号, 最新のエンジン};
use blitz_design::{MValueObject, M不変Data};

/// @explain エンジンの新しさKindとは、プロジェクトのエンジンのバージョンが、最新と比べてどこにあるかの区分のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum エンジンの新しさKind {
    最新,
    最新でない { 最新の番号: エンジンのバージョンの番号 }, // @contract 最新の祖先であり、進めるには追従の直しが要る
    mainにない, // @contract 最新の祖先でないコミットを指す(手元だけのコミットや、別のブランチのコミット)
}
impl M不変Data for エンジンの新しさKind {}
impl MValueObject for エンジンの新しさKind {}

impl エンジンの新しさKind {
    /// @explain プロジェクトのバージョンと最新と、プロジェクトのコミットが最新の祖先か(`git merge-base --is-ancestor` の答え)から、新しさを判定する。
    pub(crate) fn 最新と比べて判定する(プロジェクト: &エンジンのバージョン, 最新: &最新のエンジン, 最新の祖先か: bool) -> Self {
        let 最新のバージョン = 最新.バージョン();
        if プロジェクト.コミット() == 最新のバージョン.コミット() {
            Self::最新
        } else if 最新の祖先か {
            Self::最新でない { 最新の番号: 最新のバージョン.番号() }
        } else {
            Self::mainにない
        }
    }
    /// @explain 追従の直しの警告を出すか。
    pub(crate) fn 追従の直しが要るか(&self) -> bool {
        matches!(self, Self::最新でない { .. })
    }
}
