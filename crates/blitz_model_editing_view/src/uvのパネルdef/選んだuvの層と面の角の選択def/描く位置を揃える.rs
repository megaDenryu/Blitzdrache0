//! @explain 同じ選んだ層で同じ結果のメッシュ(同じ `Arc`)を使っているあいだは、描画用の点と線を共有する。
use super::super::uvの層の控えdef::{UVの層の控え, 選んだUVの位置List};
use super::super::uvの層の控えの元def::UVの層の控えの元;
use super::super::uvの重なりの除去::iter重なりを除いた位置;
use super::super::映しているファイルの有効なuvの層def::映しているファイルの有効なUVの層;
use super::{UVの層の表示, 選んだUVの層と面の角の選択};
use blitz_model_editing_core::面の角の識別子;
use std::{collections::BTreeSet, sync::Arc};

impl UVの層の表示 {
    pub(super) fn from控え(控え: Arc<UVの層の控え>, 選んだ面の角set: &BTreeSet<面の角の識別子>) -> Self {
        let 位置 = if 選んだ面の角set.is_empty() {
            Vec::new()
        } else {
            iter重なりを除いた位置(控え.映している層().iter選んだ面の角(選んだ面の角set).map(|角| 角.位置()), 選んだ面の角set.len()).collect()
        };
        Self::取得済み {
            控え,
            選んだ位置: Arc::new(選んだUVの位置List::new(位置)),
        }
    }
}

impl 選んだUVの層と面の角の選択 {
    pub(in super::super) fn find控え(&self) -> Option<&Arc<UVの層の控え>> {
        match &self.表示 {
            UVの層の表示::未取得(_) => None,
            UVの層の表示::取得済み { 控え, .. } => Some(控え),
        }
    }

    pub(in super::super) fn find図形list(&self, 移動: Option<super::super::動かす面の角def::UVの仮の移動<'_>>) -> Option<Vec<sengen_egui::図形>> {
        match &self.表示 {
            UVの層の表示::未取得(_) => None,
            UVの層の表示::取得済み { 控え, 選んだ位置 } => Some(match 移動 {
                Some(移動) => 控え.calc仮に動かした図形list(移動),
                None => 控え.calc図形list(選んだ位置.位置list()),
            }),
        }
    }

    // @explain @contract 選んだ層が映しているファイルの UV の層であることは、受け取る 有効な層 の生成時に確認済みである。有効な層はこの選択の選んだ層から作ったものである。控えが、同じ選んだ層の、今の結果と同じメッシュ(同じ `Arc`)から作ったものなら、そのまま使う。
    pub(in super::super) fn withファイルの控え(&self, 有効な層: &映しているファイルの有効なUVの層<'_, '_>) -> Self {
        let 元 = UVの層の控えの元::選んだUVの層(有効な層.選んだ層());
        let 今の結果 = 有効な層.find_uvを置いた結果();
        if self.find控え().is_some_and(|控え| 今の結果.is_some_and(|結果| 控え.同じ元とメッシュか(元, 結果.共有メッシュ()))) {
            return self.clone();
        }
        let 表示 = UVの層の控え::find(有効な層).map_or(UVの層の表示::未取得(有効な層.選んだ層()), |控え| UVの層の表示::from控え(Arc::new(控え), self.面の角set()));
        Self { 表示, ..self.clone() }
    }
}
