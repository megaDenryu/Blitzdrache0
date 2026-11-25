//! 選んだ層の線と点、面の角の選択から強調する位置を揃える。
use super::選んだUVの層と面の角の選択;
use crate::uvのパネルdef::uvの層の控えdef::{UVの層の控え, 選んだUVの位置list};
use crate::uvのパネルdef::uvの重なりの除去::iter重なりを除いた位置;
use crate::uvのパネルdef::映しているuvの層def::映しているUVの層;
use crate::映しているファイルdef::映しているファイル;
use std::sync::Arc;

impl 選んだUVの層と面の角の選択 {
    /// ファイルの更新時は線と点も作り直す。面の角の選び替えでは強調する点だけを作り直す。
    pub(in super::super) fn withファイルの控え(&self, ファイル: &映しているファイル<'_>) -> Self {
        let 同じ層 = self.控え.as_ref().filter(|控え| 控え.ファイル == ファイル.識別子と更新番号());
        if 同じ層.is_some() && self.選んだ位置.is_some() {
            return self.clone();
        }
        let Some(層) = 映しているUVの層::find(ファイル, self.選んだ層) else {
            return Self {
                控え: None, 選んだ位置: None, ..self.clone()
            };
        };
        let 控え = 同じ層.cloned().unwrap_or_else(|| Arc::new(UVの層の控え::from層(self.選んだ層.層(), &層)));
        let 選んだ位置 = if self.面の角set().is_empty() {
            Vec::new()
        } else {
            iter重なりを除いた位置(層.iter選んだ面の角(self.面の角set()).map(|角| 角.位置()), self.選んだ面の角の数()).collect()
        };
        Self {
            控え: Some(控え),
            選んだ位置: Some(Arc::new(選んだUVの位置list(選んだ位置))),
            ..self.clone()
        }
    }
}
