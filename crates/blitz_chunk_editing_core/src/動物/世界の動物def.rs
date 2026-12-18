//! @proof @contract @purpose @see 世界の動物: 世界のファイルが持つ、世界に置いた動物の配置list。世界の中で識別子は重複しない。チャンクごとに分けず、世界に1つの集まりで持つ。
//! チャンクごとに分けないのは、チャンクの境を越えて動かす1回の操作を、2つのチャンクの配置listにまたがる取り消しにしないためである。
//! 配置listの順は置いた順であり、保存の形へ書く順である。削除の取り消しは、消した配置を元の添字へ戻す。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「動物」の3と5。

use blitz_design::{MEntity, MValueObject, M不変Data};
use blitz_math::大域ワールド位置;

use crate::{三次元の回転, 動物の確認Error, 動物の識別子, 動物の配置, 動物定義, 画面に出す名前, 軸ごとの大きさ, 配置情報のTransform};

/// @proof 世界の動物とは、世界に置いた動物の配置の、識別子が重複しない集まりのことである。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct 世界の動物(Vec<動物の配置>);

impl M不変Data for 世界の動物 {}
impl MValueObject for 世界の動物 {}

impl 世界の動物 {
    /// @explain @contract 配置listの識別子が重複しないことを検査して作る。保存の形から読むときに使う。
    pub fn try_from配置list(配置list: Vec<動物の配置>) -> Result<Self, 動物の確認Error> {
        let 重複がある = 配置list.iter().enumerate().any(|(添字, 配置)| 配置list[..添字].iter().any(|前| 前.識別子() == 配置.識別子()));
        if 重複がある {
            return Err(動物の確認Error::同じ識別子の動物がすでにある);
        }
        Ok(Self(配置list))
    }

    /// @contract 置いた順の配置list。
    pub fn 配置list(&self) -> &[動物の配置] {
        &self.0
    }

    /// @explain 動物が1匹もいないか。保存するときに動物の区画を書かないかを決める。
    pub fn 空か(&self) -> bool {
        self.0.is_empty()
    }

    pub fn find配置(&self, 識別子: &動物の識別子) -> Option<&動物の配置> {
        self.0.iter().find(|配置| 配置.識別子() == 識別子)
    }

    /// @explain @contract 名指した識別子の動物が世界にあることを確認する。無ければ `名指した動物が無い` を返す。
    pub fn check名指した動物がある(&self, 識別子: &動物の識別子) -> Result<(), 動物の確認Error> {
        if self.0.iter().any(|配置| 配置.識別子() == 識別子) {
            Ok(())
        } else {
            Err(動物の確認Error::名指した動物が無い)
        }
    }

    /// @explain @contract 位置へ定義の動物を置く配置。回転なし・大きさ1であり、識別子は `<定義の表記>_<番号>`、名前は `<表示名> <番号>` である。番号は、この世界で識別子が使われていない最小の番号(1から数える)である。位置の成分が有限でなければ拒む。
    pub fn try_calc置く動物の配置(&self, 定義: &動物定義, 位置: 大域ワールド位置) -> Result<動物の配置, 動物の確認Error> {
        let 識別子の番号 = |番号: &u32| 動物の識別子::from定義と番号(定義.識別子(), *番号);
        let 番号 = (1..=u32::MAX)
            .find(|番号| self.find配置(&識別子の番号(番号)).is_none())
            .unwrap_or_else(|| panic!("世界の動物が u32 の全部の番号を使い切ることは無いという前提が破られた"));
        let 名前 = 画面に出す名前::try_new(format!("{} {番号}", 定義.表示名()))?;
        let transform = 配置情報のTransform::new(位置, 三次元の回転::default(), 軸ごとの大きさ::default());
        動物の配置::try_new(識別子の番号(&番号), 定義.識別子(), transform, 名前)
    }

    // @contract @coupled 配置listの末尾へ配置を足した値。前提: 同じ識別子の動物は無い(コマンドの検査が確認する)。
    pub(crate) fn with末尾へ足した配置(self, 配置: 動物の配置) -> Self {
        let mut 配置list = self.0;
        配置list.push(配置);
        Self(配置list)
    }

    // @explain @contract 識別子の配置を書き換えた値と、書き換える前の配置。前提: 識別子の動物がある。
    pub(crate) fn 配置を書き換えた値と前の配置(self, 識別子: &動物の識別子, 書き換え: impl FnOnce(動物の配置) -> 動物の配置) -> (Self, 動物の配置) {
        let mut 配置list = self.0;
        let 添字 = 添字を探す(&配置list, 識別子);
        let 前の配置 = 配置list[添字].clone();
        配置list[添字] = 書き換え(前の配置.clone());
        (Self(配置list), 前の配置)
    }

    // @explain @contract 識別子の配置を取り除いた値と、取り除いた配置と、その配置listの中の添字。前提: 識別子の動物がある。
    pub(crate) fn 配置を取り除いた値と取り除いた配置と添字(self, 識別子: &動物の識別子) -> (Self, 動物の配置, usize) {
        let mut 配置list = self.0;
        let 添字 = 添字を探す(&配置list, 識別子);
        let 配置 = 配置list.remove(添字);
        (Self(配置list), 配置, 添字)
    }

    // @explain @contract 配置listの添字の位置へ配置を戻した値。前提: 添字は取り除いたときの添字であり、配置listの長さ以下である。
    pub(crate) fn with添字へ戻した配置(self, 添字: usize, 配置: 動物の配置) -> Self {
        let mut 配置list = self.0;
        配置list.insert(添字, 配置);
        Self(配置list)
    }
}

// @explain 配置listの中の識別子の配置の添字。
fn 添字を探す(配置list: &[動物の配置], 識別子: &動物の識別子) -> usize {
    配置list.iter().position(|配置| 配置.識別子() == 識別子).unwrap_or_else(|| panic!("名指した動物が世界にあることを検査が通したという前提が破られた"))
}
