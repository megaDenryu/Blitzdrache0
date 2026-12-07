//! 押し出しの控え: 手動編集の層の箱の中の「押し出す」が覚える値。押し出しの設定と、押し出しを縛る鏡の面の列の組。
//! 参照: `_doc/設計/鏡像の縛りの残りと健康診断の読みやすさ/任務M2の設計.md` の 11.1。

#[cfg(test)]
#[path = "押し出しの控えdef/押し出しの控え足場tests.rs"]
mod 押し出しの控え足場tests;

use blitz_design::{MValueObject, M不変Data};

use super::押し出しを縛る鏡の面def::押し出しを縛る鏡の面;
use super::押し出しを縛る鏡の面listdef::押し出しを縛る鏡の面List;
use crate::{層の識別子, 押し出しの設定};

/// 押し出しの控えとは、押し出す操作を箱へ足すコマンドの確認のときに作り、箱の中の「押し出す」が覚える値のことである。押し出しの設定と、その手動編集の層より上にあった効く鏡像の層からコピーした鏡の面の列の組である。
/// 押し出しの計算は上の鏡像の層を知らず、この控えが持つ鏡の面だけでふたの頂点を縛る。上に効く鏡像の層が無かったときは、鏡の面の列は空であり、縛らない。
#[derive(Debug, Clone, PartialEq)]
pub struct 押し出しの控え {
    設定: 押し出しの設定,
    縛る鏡の面list: 押し出しを縛る鏡の面List,
}

impl M不変Data for 押し出しの控え {}
impl MValueObject for 押し出しの控え {}

impl 押し出しの控え {
    // 押し出しの設定と、押し出しを縛る鏡の面の列から作る。
    pub(crate) fn from設定と縛る鏡の面list(設定: 押し出しの設定, 縛る鏡の面list: 押し出しを縛る鏡の面List) -> Self {
        Self { 設定, 縛る鏡の面list }
    }

    /// 押し出しの設定(押し出す距離)。
    pub fn 設定(&self) -> &押し出しの設定 {
        &self.設定
    }

    pub(crate) fn 縛る鏡の面list(&self) -> &押し出しを縛る鏡の面List {
        &self.縛る鏡の面list
    }

    // 鏡の面の列を置き換えた控え。
    fn with縛る鏡の面list(&self, 縛る鏡の面list: 押し出しを縛る鏡の面List) -> Self {
        Self { 設定: self.設定, 縛る鏡の面list }
    }

    // 並べ替えで手動編集の層より上へ来た効く鏡像の層からコピーした鏡の面を足した控え。
    #[must_use]
    pub(crate) fn with鏡の面を足した(&self, 足す鏡の面list: impl IntoIterator<Item = 押し出しを縛る鏡の面>) -> Self {
        self.with縛る鏡の面list(self.縛る鏡の面list.with鏡の面を足した(足す鏡の面list))
    }

    // 並べ替えで手動編集の層より下へ行った鏡像の層の鏡の面を外した控え。
    #[must_use]
    pub(crate) fn with鏡像の層を外した(&self, 外す鏡像の層list: &[層の識別子]) -> Self {
        self.with縛る鏡の面list(self.縛る鏡の面list.with鏡像の層を外した(外す鏡像の層list))
    }
}
