//! @explain 登録した道具Listの各要素が持つ、世界とモデルの区別と種類ごとの道具の扱い方。

use blitz_chunk_editing_view::地面の表示Error;

use super::super::編集中のタブのファイルdef::編集中のタブにするもの;
use super::モデルを編集する道具def::モデルを編集する道具;
use super::シーンを編集する道具def::シーンを編集する道具;
use super::描く前の道具kind::描く前の道具Kind;
use super::編集の道具def::編集の道具;
use super::骨の線を画面へ置く::骨の線を画面へ置く;
use super::{ギズモの線を置くときに借りるもの, ドラッグで仮に当てた値, 描く前に借りるもの, 視点を整えた後に借りるもの, 道具が借りるもの};

pub(super) enum 種類で分けた編集の道具 {
    /// @explain シーンのファイルを編集中のタブのファイルとする道具。
    シーン(Box<dyn シーンを編集する道具>),
    /// @explain 編集中のプレハブを編集中のタブのファイルとする道具。
    モデル(Box<dyn モデルを編集する道具>),
}

impl 種類で分けた編集の道具 {
    pub(super) fn as編集の道具(&self) -> &dyn 編集の道具 {
        match self {
            Self::シーン(道具) => 道具.as_ref(),
            Self::モデル(道具) => 道具.as_ref(),
        }
    }

    pub(super) fn as編集の道具mut(&mut self) -> &mut (dyn 編集の道具 + 'static) {
        match self {
            Self::シーン(道具) => 道具.as_mut(),
            Self::モデル(道具) => 道具.as_mut(),
        }
    }

    pub(super) fn シーンの道具(&self) -> Option<&dyn シーンを編集する道具> {
        match self {
            Self::シーン(道具) => Some(道具.as_ref()),
            Self::モデル(_) => None,
        }
    }

    pub(super) fn シーンの道具mut(&mut self) -> Option<&mut (dyn シーンを編集する道具 + 'static)> {
        match self {
            Self::シーン(道具) => Some(道具.as_mut()),
            Self::モデル(_) => None,
        }
    }

    pub(super) fn 押し下げで決まる編集中のタブのファイル(&self, 借りるもの: &道具が借りるもの<'_>) -> Option<編集中のタブにするもの> {
        match self {
            Self::シーン(_) => Some(編集中のタブにするもの::シーンを編集するファイル),
            Self::モデル(道具) => 道具.押し下げで決まる編集中のタブのファイル(借りるもの),
        }
    }

    pub(super) fn ドラッグで仮に当てた値(&self) -> ドラッグで仮に当てた値<'_> {
        match self {
            Self::シーン(_) => ドラッグで仮に当てた値::default(),
            Self::モデル(道具) => 道具.ドラッグで仮に当てた値(),
        }
    }

    /// @explain @contract シーンの道具でもモデルの骨を描く。モデルの道具は仮の値を揃えてから骨を描き、その上にギズモを描く。
    pub(super) fn 骨の線とギズモの線を画面へ置く(&mut self, 借りるもの: &mut ギズモの線を置くときに借りるもの<'_>) {
        match self {
            Self::シーン(_) => 骨の線を画面へ置く(ドラッグで仮に当てた値::default(), 借りるもの),
            Self::モデル(道具) => {
                道具.ドラッグで仮に当てた値とギズモの原点を揃える(借りるもの);
                骨の線を画面へ置く(道具.ドラッグで仮に当てた値(), 借りるもの);
                道具.ギズモの線を画面へ置く(借りるもの);
            }
        }
    }

    pub(super) fn try_描く前に揃える(&mut self, 借りるもの: &mut 描く前に借りるもの<'_>, 道具の区分: 描く前の道具Kind) -> Result<(), 地面の表示Error> {
        match self {
            Self::シーン(道具) => 道具.try_描く前に揃える(借りるもの, 道具の区分),
            Self::モデル(道具) => {
                道具.描く前に揃える(借りるもの.シーンビュー, 道具の区分);
                Ok(())
            }
        }
    }

    /// @explain @purpose 視点を整えた後に、持つ値を今の視点へ揃え直させる。シーンの道具は揃え直す値を持たないので、モデルの道具にだけ渡す。
    pub(super) fn 視点を整えた後に揃え直す(&mut self, 借りるもの: &mut 視点を整えた後に借りるもの<'_>) {
        match self {
            Self::シーン(_) => {}
            Self::モデル(道具) => 道具.視点を整えた後に揃え直す(借りるもの),
        }
    }
}
