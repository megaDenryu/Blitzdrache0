//! @purpose @explain @contract チャンクごとの値: 世界の区画割りの全部のチャンクに、値を1つずつ持つ集まり。チャンクごとの構造(散布の設定・見下ろし図の下書きなど)をシーンのファイルが持つための入れ物である。
//! 値の順はiterチャンクの格子点の範囲(`世界の区画割り::iterチャンクの格子点の範囲`)と同じく、南北の番号を外側、東西の番号を内側にした昇順であり、保存の形がチャンクごとの区画を書く順もこの順である。
//! 値を書き換える操作は自分自身を値で受けて新しい値を返し、元の値を書き換えない。

use blitz_design::{MValueObject, M不変Data};

use crate::{チャンクの格子点の範囲, チャンク座標, 世界の区画割り};

/// @explain チャンクごとの値とは、世界の区画割りと、そのチャンクの格子点の範囲の順にチャンク1つにつき1つずつ並べた値の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct チャンクごとの値<値> {
    区画割り: 世界の区画割り,
    値list: Vec<値>,
}

impl<値: Clone> M不変Data for チャンクごとの値<値> {}
impl<値: Clone + PartialEq> MValueObject for チャンクごとの値<値> {}

impl<値: Clone> チャンクごとの値<値> {
    pub fn 範囲ごとに求めて作る(区画割り: 世界の区画割り, 求め方: impl FnMut(チャンクの格子点の範囲) -> 値) -> Self {
        Self {
            区画割り,
            値list: 区画割り.iterチャンクの格子点の範囲().map(求め方).collect(),
        }
    }

    pub fn 区画割り(&self) -> 世界の区画割り {
        self.区画割り
    }

    /// @explain チャンク座標のチャンクの値。座標が区画割りの外なら無い。
    pub fn 座標の値(&self, 座標: チャンク座標) -> Option<&値> {
        self.添字(座標).map(|添字| &self.値list[添字])
    }

    /// @explain チャンクの格子点の範囲と値の組を、範囲の順に並べる。
    pub fn iter範囲と値(&self) -> impl Iterator<Item = (チャンクの格子点の範囲, &値)> + '_ {
        self.区画割り.iterチャンクの格子点の範囲().zip(self.値list.iter())
    }

    /// @explain チャンク座標のチャンクの値を置き換えた値を返す。座標が区画割りの外なら無い。
    pub fn with座標の値(self, 座標: チャンク座標, 新しい値: 値) -> Option<Self> {
        let 添字 = self.添字(座標)?;
        let mut 値list = self.値list;
        値list[添字] = 新しい値;
        Some(Self { 値list, ..self })
    }

    /// @explain @purpose チャンク座標のチャンクの値を、今の値を受けて新しい値と結果を返す書き換えで置き換えた値と、その結果を返す。座標が区画割りの外なら無い。今の値を複製せずに書き換えるために使う。
    pub fn with座標の値を書き換えた<結果>(self, 座標: チャンク座標, 書き換え: impl FnOnce(値) -> (値, 結果)) -> Option<(Self, 結果)> {
        let 添字 = self.添字(座標)?;
        let mut 値list = self.値list;
        let (新しい値, 結果) = 書き換え(値list.remove(添字));
        値list.insert(添字, 新しい値);
        Some((Self { 値list, ..self }, 結果))
    }

    // @explain 区画割りの内側のチャンク座標の、値listの中の添字。
    fn 添字(&self, 座標: チャンク座標) -> Option<usize> {
        let 範囲 = self.区画割り.チャンクの格子点の範囲(座標)?;
        let 数 = usize::from(self.区画割り.一軸あたりのチャンク数().数());
        let 東西 = usize::try_from(範囲.チャンク座標().東西の番号()).ok()?;
        let 南北 = usize::try_from(範囲.チャンク座標().南北の番号()).ok()?;
        Some(南北 * 数 + 東西)
    }
}
