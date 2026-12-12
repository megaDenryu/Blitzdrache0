//! 置き方の計画は、根と形の配置を描く物の組み立てへ渡し、スキンの形ごとに借りたスキンウェイトつきのメッシュを重みの表へ渡す。木とメッシュの読み取りは作成時に済ませる。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{スキンウェイトつきのメッシュ, 形の識別子};
use blitz_prefab_editing_core::{Transform付きゲームオブジェクト, ゲームオブジェクト, ゲームオブジェクトの識別子, プレハブ};
use thiserror::Error;

use crate::まとめ方の閾値;
use crate::動く部分木の根def::{計画の根, 計画の根の添字};
use crate::形の分類::{try_形を分類する, 最終結果の特徴};
use crate::形の置き場所def::形の置き場所;
use crate::根と形の走査::try_calc根ごとの配置;

/// 描く物の組み立てがメッシュを組むために読む根と形の配置と、重みの表が読むスキンの形のメッシュ。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 置き方の計画<'プレハブ> {
    根の列: Vec<計画の根>,
    形の置き場所の列: Vec<形の置き場所>,
    スキンの形map: BTreeMap<形の識別子, スキンウェイトつきのメッシュ<'プレハブ>>, // 置き場所の列にスキンとして現れる形だけ
}

impl M不変Data for 置き方の計画<'_> {}
impl MValueObject for 置き方の計画<'_> {}

/// 形の最終結果または配置に使う変換から計画を作れない理由。
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum 置き方の計画Error {
    /// 実行用の値へ変換できないインスタンス。
    #[error("ゲームオブジェクト{}はプレハブのインスタンスのため書き出せない", .0.番号())]
    プレハブのインスタンスを書き出せない(ゲームオブジェクトの識別子),
    /// プレハブにその形の計算したメッシュがない。
    #[error("形{}の最終結果を読めない", .0.番号())]
    形の最終結果が無い(形の識別子),
    /// 根または形の配置に使う変換か、その逆変換が非有限である。
    #[error("ゲームオブジェクト{}の掛け切った変換またはその逆変換が有限でない", .0.番号())]
    掛け切った変換が不正(ゲームオブジェクトの識別子),
}

impl M不変Data for 置き方の計画Error {}
impl MValueObject for 置き方の計画Error {}

impl<'プレハブ> 置き方の計画<'プレハブ> {
    /// 木の先行順と最終結果のメッシュから根と描き方を決める。
    pub(crate) fn try_fromプレハブ(プレハブ: &'プレハブ プレハブ, 閾値: まとめ方の閾値) -> Result<Self, 置き方の計画Error> {
        let mut 根の列 = Vec::new();
        let mut 形の置き場所の列 = Vec::new();
        let mut 形の特徴: BTreeMap<形の識別子, 最終結果の特徴<'プレハブ>> = BTreeMap::new();
        for (添字, (根, 配置)) in try_calc根ごとの配置(プレハブ.木())?.into_iter().enumerate() {
            根の列.push(根);
            try_形を分類する(プレハブ, 計画の根の添字::new(添字), 配置, 閾値, &mut 形の特徴, &mut 形の置き場所の列)?;
        }
        let スキンの形map = 形の特徴.into_iter().filter_map(|(形, 特徴)| 特徴.スキンの形のメッシュ().map(|メッシュ| (形, メッシュ))).collect();
        Ok(Self {
            根の列,
            形の置き場所の列,
            スキンの形map,
        })
    }

    /// プレハブ全体の根を先頭とする先行順の列。
    pub(crate) fn 根の列(&self) -> &[計画の根] {
        &self.根の列
    }

    /// 根ごとにまとめる形、インスタンス、スキンの順で並ぶ。
    pub(crate) fn 形の置き場所の列(&self) -> &[形の置き場所] {
        &self.形の置き場所の列
    }

    /// 置き場所の列にスキンとして現れる形ごとの、スキンウェイトつきのメッシュ。形の識別子の順である。
    pub(crate) fn スキンの形map(&self) -> &BTreeMap<形の識別子, スキンウェイトつきのメッシュ<'プレハブ>> {
        &self.スキンの形map
    }
}

pub(super) fn try_配置する物(識別子: ゲームオブジェクトの識別子, 物: &ゲームオブジェクト) -> Result<Option<&Transform付きゲームオブジェクト>, 置き方の計画Error> {
    match 物 {
        ゲームオブジェクト::整理用(_) => Ok(None),
        ゲームオブジェクト::Transform付き(物) => Ok(Some(物)),
        ゲームオブジェクト::プレハブのインスタンス { .. } => Err(置き方の計画Error::プレハブのインスタンスを書き出せない(識別子)),
    }
}
