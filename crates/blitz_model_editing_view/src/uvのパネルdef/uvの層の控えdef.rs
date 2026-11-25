//! 同じファイルの更新番号と層では、面の線と点、および最初の島選択で求めた島を共有する。
use super::uvの図形::面の図形list;
use super::uvの線分def::UVの線分;
use super::uvの重なりの除去::{iter重なりを除いた位置, iter重なりを除いた線分};
use super::映しているuvの層def::映しているUVの層;
use blitz_design::M共有される不変Data;
use blitz_editor_core::開いている編集ファイルの識別子と更新番号;
use blitz_model_editing_core::{UVの位置, 層の識別子, 面の角の番号};
use sengen_egui::図形;
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// ファイルの更新番号と層で決まる描画用の点・線分と、島の列。
#[derive(Debug)]
pub(super) struct UVの層の控え {
    pub(super) ファイル: 開いている編集ファイルの識別子と更新番号,
    層: 層の識別子,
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
    pub(super) fn from層(識別子: 層の識別子, 層: &映しているUVの層<'_>) -> Self {
        let 数 = 層.面の角の数();
        Self {
            ファイル: 層.ファイルの識別子と更新番号(),
            層: 識別子,
            線分list: iter重なりを除いた線分(層.iter面の線分(), 数).collect(),
            位置list: iter重なりを除いた位置(層.iter_uvを置いた面の角().map(|角| 角.位置()), 数).collect(),
            島list: OnceLock::new(),
        }
    }

    pub(super) fn calc図形list(&self, 選んだ位置: &[UVの位置]) -> Vec<図形> {
        面の図形list(self.線分list.iter().copied(), self.位置list.iter().copied(), 選んだ位置.iter().copied())
    }

    pub(super) fn calc島の面の角set(&self, 層: &映しているUVの層<'_>, 拾った: &BTreeSet<面の角の番号>) -> BTreeSet<面の角の番号> {
        self.島list.get_or_init(|| 層.calc島list()).iter().filter(|島| 島.iter().any(|角| 拾った.contains(角))).flatten().copied().collect()
    }
}

/// 選択を替えたときだけ求め、ドラッグと視点の操作で共有する強調点の位置。
#[derive(Debug, PartialEq, Eq)]
pub(super) struct 選んだUVの位置list(pub(super) Vec<UVの位置>);

impl M共有される不変Data for 選んだUVの位置list {}
