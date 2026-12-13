//! 置き方の計画は、根と形の配置を描く物の組み立てへ渡し、スキンの形ごとに借りたスキンウェイトつきのメッシュを重みの表へ渡す。出現の木とメッシュの読み取りは作成時に済ませる。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use blitz_engine::元のゲームオブジェクトへの経路;
use blitz_model_editing_core::スキンウェイトつきのメッシュ;
use blitz_prefab_editing_core::{アセットの識別子, プレハブ, 止まった所の無い出現の木};
use thiserror::Error;

use crate::まとめ方の閾値;
use crate::出現の配置::try_calc根ごとの配置;
use crate::形の分類::形の分類;
use crate::形の置き場所def::形の置き場所;
use crate::形の鍵;
use crate::計画の根def::{計画の根, 計画の根の添字};

/// 描く物の組み立てがメッシュを組むために読む根と形の配置と、重みの表が読むスキンの形のメッシュ。借りた参照を持ち、1回の書き出しの呼び出しの中だけで生きる作業の値なので、`M不変Data` の定義(参照を持てない)に当たらず、設計解釈マーカーを付けない。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 置き方の計画<'プレハブ> {
    根の列: Vec<計画の根>,
    形の置き場所の列: Vec<Vec<形の置き場所>>,
    スキンの形map: BTreeMap<形の鍵, スキンウェイトつきのメッシュ<'プレハブ>>, // 置き場所の列にスキンとして現れる形だけ
}

/// 形の最終結果または配置に使う変換から計画を作れない理由。
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum 置き方の計画Error {
    /// プレハブにその形の計算したメッシュがない。
    #[error("形{0:?}の最終結果を読めない")]
    形の最終結果が無い(形の鍵),
    /// 根または形の配置に使う変換か、その逆変換が非有限である。値は、そのゲームオブジェクトの元のゲームオブジェクトへの経路である。
    #[error("ゲームオブジェクト{0:?}の掛け切った変換またはその逆変換が有限でない")]
    掛け切った変換が不正(元のゲームオブジェクトへの経路),
}

impl M不変Data for 置き方の計画Error {}
impl MValueObject for 置き方の計画Error {}

impl<'プレハブ> 置き方の計画<'プレハブ> {
    /// 止まった所の無い出現の木の先行順と、展開で届いたプレハブの最終結果のメッシュから、根と描き方を決める。
    pub(crate) fn try_from出現の木(
        木: 止まった所の無い出現の木<'_, 'プレハブ>, プレハブmap: &BTreeMap<アセットの識別子, &'プレハブ プレハブ>, 閾値: まとめ方の閾値
    ) -> Result<Self, 置き方の計画Error> {
        let mut 根の列 = Vec::new();
        let mut 形の置き場所の列 = Vec::new();
        let mut 分類 = 形の分類::new(プレハブmap, 閾値);
        for (添字, (根, 配置)) in try_calc根ごとの配置(木)?.into_iter().enumerate() {
            根の列.push(根);
            形の置き場所の列.push(分類.try_形を分類する(計画の根の添字::new(添字), 配置)?);
        }
        let スキンの形map = 分類.intoスキンの形map();
        Ok(Self {
            根の列, 形の置き場所の列, スキンの形map
        })
    }

    /// プレハブ全体の根を先頭とする先行順の列。
    pub(crate) fn 根の列(&self) -> &[計画の根] {
        &self.根の列
    }

    /// 根ごとにまとめる形、インスタンス、スキンの順で並ぶ。
    pub(crate) fn 形の置き場所の列(&self) -> &[Vec<形の置き場所>] {
        &self.形の置き場所の列
    }

    /// 置き場所の列にスキンとして現れる形ごとの、スキンウェイトつきのメッシュ。形の鍵の順である。
    pub(crate) fn スキンの形map(&self) -> &BTreeMap<形の鍵, スキンウェイトつきのメッシュ<'プレハブ>> {
        &self.スキンの形map
    }
}
