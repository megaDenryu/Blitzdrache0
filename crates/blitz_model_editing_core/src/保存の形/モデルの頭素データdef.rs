//! モデルの頭素データ: モデルの頭と塊の列の頭に書く JSON。名前付きの画像Map(画像ごとの識別子・名前・幅・高さと、次に発行する画像の識別子)と材質Mapを書く。
//! 頭は塊の識別子を書かず、塊を判断4の並び(形の塊1つの後に、画像を識別子の順に、各画像の区画の塊を格子の位置の順に)で指す。読む側は、画像の寸法から区画の数を求めて塊の列を切り分ける。塊の識別子は層3の目録だけが持つ。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断4。

use std::sync::Arc;

use blitz_editor_core::{ファイルと使い回す符号化結果, 識別子の付いた塊};
use serde::{Deserialize, Serialize};

use super::モデルの形素データdef::モデルの形素データ;
use super::モデルの符号化結果def::モデルの符号化結果;
use super::名前付きの画像map素データdef::名前付きの画像map素データ;
use super::材質map素データdef::材質map素データ;
use super::{モデルのreadError, モデルの値の確認Error};
use crate::モデルのファイル;
use crate::モデルの編集ファイル::モデル全体の値;

#[derive(Serialize, Deserialize)]
pub(crate) struct モデルの頭素データ {
    名前付きの画像map: 名前付きの画像map素データ,
    材質map: 材質map素データ,
}

impl モデルの頭素データ {
    pub(crate) fn fromモデルのファイル(ファイル: &モデルのファイル) -> Self {
        Self {
            名前付きの画像map: 名前付きの画像map素データ::from名前付きの画像map(ファイル.名前付きの画像map()),
            材質map: 材質map素データ::from材質map(ファイル.材質map()),
        }
    }

    pub(crate) fn toバイト列(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_else(|理由| panic!("モデルの頭素データは JSON へ書ける(書けなかったのはバグである): {理由}"))
    }

    pub(crate) fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, モデルのreadError> {
        Ok(serde_json::from_slice(バイト列)?)
    }

    // 塊の数が頭から求めた数(形の塊の1と、画像の区画の数の和)と等しいことを確かめてから、形の塊と区画の塊を読み、値を確認してモデルのファイルと、読んだ塊で満たしたモデルの符号化結果を作る。
    // 作る手段は確認して作る関数だけであり、不変条件を破る内容(モデルの骨格に無い骨を指すスキンの層・材質Mapに無い材質を指す材質の層・名前付きの画像Mapに無い画像を指す材質を含む)は断る。
    pub(crate) fn try_intoファイルと符号化結果(self, 塊list: &[識別子の付いた塊]) -> Result<ファイルと使い回す符号化結果<モデルのファイル>, モデルのreadError> {
        let 頭から求めた数 = self.名前付きの画像map.try_calc区画の数().map_err(モデルの値の確認Error::from)?.saturating_add(1);
        let [形の塊, 区画の塊list @ ..] = 塊list else {
            return Err(モデルの値の確認Error::塊の数が頭に合わない { 塊の数: 0, 頭から求めた数 }.into());
        };
        if 塊list.len() != 頭から求めた数 {
            return Err(モデルの値の確認Error::塊の数が頭に合わない {
                塊の数: 塊list.len(), 頭から求めた数
            }
            .into());
        }
        let (積み重ね, モデルの骨格) = モデルの形素データ::try_parseバイト列(形の塊.バイト列())?.try_into積み重ねとモデルの骨格()?;
        let 材質map = self.材質map.try_into材質map().map_err(モデルの値の確認Error::from)?;
        let (名前付きの画像map, 画像ごとのmap) = self.名前付きの画像map.try_into名前付きの画像mapと符号化した区画list(区画の塊list).map_err(モデルの値の確認Error::from)?;
        let 全体の値 = モデル全体の値::from部品(モデルの骨格, 名前付きの画像map, Arc::new(材質map));
        let ファイル = モデルのファイル::try_from積み重ねとモデル全体の値(積み重ね, 全体の値).map_err(モデルの値の確認Error::from)?.with控えの識別子を計算の結果へ揃えた();
        let 符号化結果 = モデルの符号化結果::from読んだ塊(画像ごとのmap, 形の塊.clone(), 塊list);
        Ok(ファイルと使い回す符号化結果::fromファイルと使い回す符号化結果(ファイル, 符号化結果))
    }
}
