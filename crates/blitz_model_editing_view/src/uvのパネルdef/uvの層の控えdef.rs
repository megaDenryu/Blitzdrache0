//! 同じファイルの更新番号と層では、面の線と点、および最初の島選択で求めた島を共有する。層の結果とその UV の列も持ち、島の列は持ち主の結果から求める。
use super::uvの図形::面の図形list;
use super::uvの線分def::UVの線分;
use super::uvの重なりの除去::{iter重なりを除いた位置, iter重なりを除いた線分};
use super::映しているuvの層def::映しているUVの層;
use blitz_design::M共有される不変Data;
use blitz_editor_core::開いている編集ファイルの識別子と更新番号;
use blitz_model_editing_core::{UVの位置, 層の計算の結果, 面の角のUV, 面の角の番号};
use sengen_egui::図形;
use std::collections::BTreeSet;
use std::sync::{Arc, OnceLock};

/// ファイルの更新番号と層で決まる、層の結果と描画用の点・線分と、島の列。
#[derive(Debug)]
pub(super) struct UVの層の控え {
    ファイル: 開いている編集ファイルの識別子と更新番号,
    層: crate::選んだ層def::選んだ層,
    元の結果: 層の計算の結果,
    uvlist: Arc<[面の角のUV]>, // 元の結果のメッシュの UV の属性と同じ `Arc`(複製しない)
    線分list: Vec<UVの線分>,
    位置list: Vec<UVの位置>,
    島list: OnceLock<Vec<Vec<面の角の番号>>>,
}

impl M共有される不変Data for UVの層の控え {}

impl PartialEq for UVの層の控え {
    fn eq(&self, 相手: &Self) -> bool {
        self.ファイル == 相手.ファイル && self.層 == 相手.層
    }
}

impl UVの層の控え {
    /// 映しているファイルの、選んだ層が置いた UV を読める結果から作る。読めなければ無い。
    pub(super) fn find(ファイル: &crate::映しているファイルdef::映しているファイル<'_>, 選び: crate::選んだ層def::選んだ層) -> Option<Self> {
        if 選び.ファイル() != ファイル.識別子() {
            return None;
        }
        let 結果 = ファイル.find_uvを置いた結果(選び.層())?;
        let 層 = 映しているUVの層::try_from結果(結果)?;
        let 数 = 層.面の角の数();
        Some(Self {
            ファイル: ファイル.識別子と更新番号(),
            層: 選び,
            元の結果: 結果.clone(),
            uvlist: Arc::clone(結果.メッシュ().属性map().共有しているuvlist()?),
            線分list: iter重なりを除いた線分(層.iter面の線分(), 数).collect(),
            位置list: iter重なりを除いた位置(層.iter_uvを置いた面の角().map(|角| 角.位置()), 数).collect(),
            島list: OnceLock::new(),
        })
    }

    /// 控えを作ったときのファイルの識別子と更新番号。
    pub(super) fn ファイル(&self) -> 開いている編集ファイルの識別子と更新番号 {
        self.ファイル
    }

    /// 控えが持つ結果の、UV を置いた層。
    pub(super) fn 元の層(&self) -> 映しているUVの層<'_> {
        映しているUVの層::from借りた値(self.元の結果.メッシュ(), &self.uvlist)
    }

    /// 控えの鍵の1つである、選んだ層。
    pub(super) fn 選んだ層(&self) -> crate::選んだ層def::選んだ層 {
        self.層
    }

    pub(super) fn calc図形list(&self, 選んだ位置: &[UVの位置]) -> Vec<図形> {
        面の図形list(self.線分list.iter().copied(), self.位置list.iter().copied(), 選んだ位置.iter().copied())
    }

    pub(super) fn calc仮の移動の図形list(&self, 移動: super::動かす面の角def::UVの仮の移動<'_>) -> Vec<図形> {
        self.元の層().calc仮に動かした図形list(移動)
    }

    pub(super) fn calc島の面の角set(&self, 拾った: &BTreeSet<面の角の番号>) -> BTreeSet<面の角の番号> {
        self.島list.get_or_init(|| self.元の層().calc島list()).iter().filter(|島| 島.iter().any(|角| 拾った.contains(角))).flatten().copied().collect()
    }
}

/// 選択を替えたときだけ求め、ドラッグと視点の操作で共有する強調点の位置。
#[derive(Debug, PartialEq, Eq)]
pub(super) struct 選んだUVの位置list(Vec<UVの位置>);

impl M共有される不変Data for 選んだUVの位置list {}

impl 選んだUVの位置list {
    /// 強調する点の位置の列から作る。
    pub(super) fn new(位置list: Vec<UVの位置>) -> Self {
        Self(位置list)
    }

    /// 強調する点の位置の列。
    pub(super) fn 位置list(&self) -> &[UVの位置] {
        &self.0
    }
}
