//! 描くトラック: トラックの行を描くために、トラック1本から写し取る、名前とクリップの区間と種類の名前とシグナルの時刻と種類の名前。種類のデータは写さない。
//! 描画ごとに写すため、種類のデータが大きくなっても、描画の費用がデータの大きさに比例しない。

use blitz_design::{MValueObject, M不変Data};
use blitz_timeline::{クリップの区間, タイムラインの時刻, トラック, トラックの名前, 種類の名前};

/// 描くクリップとは、クリップの区間と種類の名前の組のことである。種類のデータを持たない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 描くクリップ {
    区間: クリップの区間,
    種類: Option<種類の名前>,
}

impl M不変Data for 描くクリップ {}
impl MValueObject for 描くクリップ {}

impl 描くクリップ {
    /// クリップが占める区間。
    pub(crate) fn 区間(&self) -> &クリップの区間 {
        &self.区間
    }

    /// クリップの種類の名前。無ければ無い。
    pub(crate) fn 種類(&self) -> Option<&種類の名前> {
        self.種類.as_ref()
    }
}

/// 描くシグナルとは、シグナルの時刻と種類の名前の組のことである。種類のデータを持たない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 描くシグナル {
    時刻: タイムラインの時刻,
    種類: Option<種類の名前>,
}

impl M不変Data for 描くシグナル {}
impl MValueObject for 描くシグナル {}

impl 描くシグナル {
    /// シグナルの時刻。
    pub(crate) fn 時刻(&self) -> タイムラインの時刻 {
        self.時刻
    }

    /// シグナルの種類の名前。無ければ無い。
    pub(crate) fn 種類(&self) -> Option<&種類の名前> {
        self.種類.as_ref()
    }
}

/// 描くトラックとは、トラック1本の、名前と描くクリップの並びと描くシグナルの並びの組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 描くトラック {
    名前: トラックの名前,
    クリップlist: Vec<描くクリップ>,
    シグナルlist: Vec<描くシグナル>,
}

impl M不変Data for 描くトラック {}
impl MValueObject for 描くトラック {}

impl 描くトラック {
    /// トラックから、描くのに要る値だけを写し取る。並びの順は保つ。
    pub(crate) fn fromトラック(トラック: &トラック) -> Self {
        Self {
            名前: トラック.名前().clone(),
            クリップlist: トラック
                .クリップlist()
                .iter()
                .map(|クリップ| 描くクリップ {
                    区間: *クリップ.区間(),
                    種類: クリップ.種類().cloned(),
                })
                .collect(),
            シグナルlist: トラック
                .シグナルlist()
                .iter()
                .map(|シグナル| 描くシグナル {
                    時刻: シグナル.時刻(),
                    種類: シグナル.種類().cloned(),
                })
                .collect(),
        }
    }

    /// トラックの名前。
    pub(crate) fn 名前(&self) -> &トラックの名前 {
        &self.名前
    }

    /// 描くクリップの並び。
    pub(crate) fn クリップlist(&self) -> &[描くクリップ] {
        &self.クリップlist
    }

    /// 描くシグナルの並び。
    pub(crate) fn シグナルlist(&self) -> &[描くシグナル] {
        &self.シグナルlist
    }
}
