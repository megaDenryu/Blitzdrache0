//! @explain ドラッグの始めに決める対象と、その対象を描く仮の移動。
use blitz_model_editing_core::{UVの移動量, 面の角の番号, 面の角の識別子};
use std::collections::BTreeSet;

#[derive(Debug, PartialEq)]
pub(super) struct 動かす面の角 {
    識別子set: BTreeSet<面の角の識別子>,
    動かすかlist: Vec<bool>,
}

impl blitz_design::M共有される不変Data for 動かす面の角 {}

impl 動かす面の角 {
    pub(super) fn 面の角set(&self) -> &BTreeSet<面の角の識別子> {
        &self.識別子set
    }

    pub(super) fn 仮の移動(&self, 移動量: UVの移動量) -> UVの仮の移動<'_> {
        UVの仮の移動 { 面の角: self, 移動量 }
    }

    pub(super) fn from番号set(層: &super::映しているuvの層def::映しているUVの層<'_>, 番号set: &BTreeSet<面の角の番号>) -> Self {
        let mut 動かすかlist = vec![false; 層.面の角の数()];
        for 番号 in 番号set {
            動かすかlist[番号.添字()] = true;
        }
        Self {
            識別子set: 層.to面の角の識別子set(番号set),
            動かすかlist,
        }
    }
}

/// @explain 押したときに決めた面の角を、現在の移動量で描くための借用。
#[derive(Clone, Copy)]
pub(super) struct UVの仮の移動<'途中> {
    面の角: &'途中 動かす面の角,
    pub(super) 移動量: UVの移動量,
}

impl UVの仮の移動<'_> {
    pub(super) fn 動かすか(&self, 添字: usize) -> bool {
        self.面の角.動かすかlist[添字]
    }
    pub(super) fn 動かす面の角の数(&self) -> usize {
        self.面の角.識別子set.len()
    }
}
