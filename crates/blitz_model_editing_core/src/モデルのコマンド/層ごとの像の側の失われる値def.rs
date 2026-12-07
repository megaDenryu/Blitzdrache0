//! 層ごとの像の側の失われる値: 並べ替えで鏡像の層をまたぐ層1つが、像の側に持つ値のうち、失われる値の数。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use super::像の側の値が失われうる層kinddef::像の側の値が失われうる層Kind;
use crate::{像の側の失われる値の数, 層の識別子};

/// 層ごとの像の側の失われる値とは、並べ替えで鏡像の層をまたぐ層1つについて、その層の識別子と種類と、像の側に持つ値のうち元の側の値の鏡で置き換わって失われる値の数の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 層ごとの像の側の失われる値 {
    層: 層の識別子,
    種類: 像の側の値が失われうる層Kind,
    数: 像の側の失われる値の数,
}

impl M不変Data for 層ごとの像の側の失われる値 {}
impl MValueObject for 層ごとの像の側の失われる値 {}

impl 層ごとの像の側の失われる値 {
    pub(crate) fn from層と種類と数(層: 層の識別子, 種類: 像の側の値が失われうる層Kind, 数: 像の側の失われる値の数) -> Self {
        Self { 層, 種類, 数 }
    }

    /// 像の側に持つ値が失われる層の識別子。
    pub fn 層(&self) -> 層の識別子 {
        self.層
    }

    /// 層の種類。
    pub fn 種類(&self) -> 像の側の値が失われうる層Kind {
        self.種類
    }

    /// 失われる値の数。数える単位は `種類().数の単位()` である。
    pub fn 数(&self) -> 像の側の失われる値の数 {
        self.数
    }
}

impl fmt::Display for 層ごとの像の側の失われる値 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "層{}が像の側に持つ{}({})", self.層.番号(), self.種類.値の名前(), self.種類.数の表記(self.数.個数()))
    }
}
