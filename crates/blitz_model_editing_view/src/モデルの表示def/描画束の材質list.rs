//! @explain @see 描画束の材質List: モデルの描画束の材質スロットごとの、描画の材質と、基本色として読む編集する画像の列。描画束の材質集合と、束の読込より前の宣言(`束の描画入力::try_基本色の画像を編集する画像にする`)の材料である。
//! 前に足した描画束の列と比べ、違えば描画束を差し替える。材質の値を変えるコマンドと、材質を割り当て直すコマンドと、画像を登録し直したときに違いが出る。画素だけの変更では違わない(区画の書き換えで済む)。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断7・13と U7 の節。

use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};
use blitz_engine::{マテリアルデータ, 材質スロットID, 材質スロット割当, 材質集合};
use blitz_model_editing_core::{材質Map, 画像の識別子, 面の材質};
use blitz_model_runtime_mesh::{to割り当てた面の材質, 未割り当ての面の材質, 材質スロットの割り振り};
use blitz_render::編集する画像の識別子;

use super::モデルの表示Error;
use super::送った画像map::送った画像Map;

/// @explain 描画束の材質Listとは、材質スロットの番号の順に並べた、各スロットの材質スロットと描画の材質と基本色として読む編集する画像(なければ None)の組の列のことである。構築した後に値が変わらない。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 描画束の材質List {
    材質list: Vec<描画束の材質>,
}

// @explain 描画束の材質とは、材質スロット1つの、スロットと描画の材質と基本色として読む編集する画像の組のことである。
#[derive(Debug, Clone, PartialEq)]
struct 描画束の材質 {
    スロット: 材質スロットID,
    マテリアル: マテリアルデータ,
    基本色の画像: Option<編集する画像の識別子>,
}

impl M不変Data for 描画束の材質List {}
impl MValueObject for 描画束の材質List {}

impl 描画束の材質List {
    /// @explain 割り振りの各スロットの面の材質を、材質Mapの材質と送った画像から描画の材質にする。未割り当てのスロットは灰色の材質にする。面が材質Mapに無い材質を指すか、材質の基本色の画像を登録していなければ断る。
    pub(super) fn try_from割り振りと材質map(割り振り: &材質スロットの割り振り, 材質map: &材質Map, 送った画像: &送った画像Map) -> Result<Self, モデルの表示Error> {
        let 材質list = 割り振り
            .iterスロット()
            .map(|(スロット, 面の材質)| match 面の材質 {
                面の材質::未割り当て => Ok(描画束の材質 {
                    スロット,
                    マテリアル: 未割り当ての面の材質(),
                    基本色の画像: None,
                }),
                面の材質::割り当てあり(識別子) => {
                    let 材質 = 材質map.find材質(識別子).ok_or(モデルの表示Error::面が材質mapに無い材質を指す(識別子))?;
                    let 基本色の画像 = 材質.基本色の画像().map(|画像| 送った画像.find描画の画像(画像).ok_or(モデルの表示Error::材質が名前付きの画像mapに無い画像を指す(画像))).transpose()?;
                    Ok(描画束の材質 {
                        スロット,
                        マテリアル: to割り当てた面の材質(材質),
                        基本色の画像,
                    })
                }
            })
            .collect::<Result<_, モデルの表示Error>>()?;
        Ok(Self { 材質list })
    }

    /// @explain 材質スロット0の1つだけを持ち、その材質で描き、画像を読まない列。全部の面をスロット0へ割り振った割り振り(面の材質の列を渡さずに作った割り振り)と組で使う。薄く描く形の描画束の材質である。
    pub(super) fn fromスロット0だけの材質(マテリアル: マテリアルデータ) -> Self {
        Self {
            材質list: vec![描画束の材質 {
                スロット: 材質スロットID::new(0),
                マテリアル,
                基本色の画像: None,
            }],
        }
    }

    /// @explain 割り振りのスロットが使う材質が、基本色の画像として参照する画像の集合。表示はこの画像だけを登録する。
    pub(super) fn find参照する画像set(割り振り: &材質スロットの割り振り, 材質map: &材質Map) -> BTreeSet<画像の識別子> {
        割り振り
            .iterスロット()
            .filter_map(|(_, 面の材質)| match 面の材質 {
                面の材質::未割り当て => None,
                面の材質::割り当てあり(識別子) => 材質map.find材質(識別子)?.基本色の画像(),
            })
            .collect()
    }

    /// @explain @contract 描画束の材質集合。スロットの番号は割り振りで重ならず、スロットは1つ以上ある。
    pub(super) fn to材質集合(&self) -> 材質集合 {
        let 割当list = self
            .材質list
            .iter()
            .map(|材質| 材質スロット割当 {
                スロット: 材質.スロット,
                マテリアル: 材質.マテリアル.clone(),
            })
            .collect();
        match 材質集合::try_new(割当list) {
            Ok(集合) => 集合,
            Err(理由) => panic!("割り振りのスロットは1つ以上あり番号が重ならないはずである(割り振りの不変条件が破れた): {理由}"),
        }
    }

    /// @explain 基本色として編集する画像を参照する材質スロットと、その画像を、スロット番号の順に取り出す。
    pub(super) fn iter基本色の画像の宣言(&self) -> impl Iterator<Item = (材質スロットID, 編集する画像の識別子)> + '_ {
        self.材質list.iter().filter_map(|材質| 材質.基本色の画像.map(|画像| (材質.スロット, 画像)))
    }

    /// @explain その番号の材質スロットの材質が、基本色の画像を持つか。UV を置いていない角を持つ面を数えるときに使う。
    pub(super) fn 画像を持つスロットか(&self, スロット: usize) -> bool {
        self.材質list.get(スロット).is_some_and(|材質| 材質.基本色の画像.is_some())
    }
}
