//! @contract @explain 格子点1つの4層の重み。4つの0から255の整数の合計が常に255であることを、作る関数が守る。
//! 造成の押し当てと急勾配の岩肌ベイクは、この値の上で1つの格子点の重みを計算し、合計255への正規化を通して新しい値を返す。

use blitz_design::{MValueObject, M不変Data};

use super::地表材質の層def::地表材質の層;
use super::正規化する前の層の重みdef::正規化する前の層の重み;

/// @proof @contract 層の重みとは、格子点1つの草・泥・岩・砂の4つの0から255の整数の重みであり、4つの合計が255である値のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 層の重み([u8; 4]);

impl M不変Data for 層の重み {}
impl MValueObject for 層の重み {}

impl 層の重み {
    /// @contract 草だけが255で、ほかの3層が0の重み。新しいファイルの地表と、合計が0の重みを正規化した結果はこの値である。
    pub const fn 草だけの重み() -> Self {
        Self([255, 0, 0, 0])
    }

    /// @explain @coupled 泥だけが255で、ほかの3層が0の重み。道路の下の泥の焼き直しが、道路下の泥の下の格子点へ書く値である。
    pub const fn 泥だけの重み() -> Self {
        Self([0, 255, 0, 0])
    }

    /// @explain @contract @coupled 草・泥・岩・砂の順に並べた4バイトの合計が255であることを検査して重みを作る。保存の形と同じ順である。
    pub fn try_from草と泥と岩と砂の順の4バイト(並べた4バイト: [u8; 4]) -> Result<Self, 層の重みの生成Error> {
        let 合計: u16 = 並べた4バイト.iter().map(|重み| u16::from(*重み)).sum();
        if 合計 != 255 {
            return Err(層の重みの生成Error::合計が255でない { 合計 });
        }
        Ok(Self(並べた4バイト))
    }

    /// @explain 草・泥・岩・砂の順に並べた4バイト。保存の形へ書く境界で使う。
    pub fn 草と泥と岩と砂の順の4バイト(&self) -> [u8; 4] {
        self.0
    }

    pub fn 層の重みを読む(&self, 層: 地表材質の層) -> u8 {
        self.0[層.配列の中の位置()]
    }

    // @explain @coupled 1つの層の重みへ加算値を足して255で止め、ほかの3層は変えずに合計255へ正規化する。ブラウザ版の `材質の筆致の塗り.ts` の1格子点ぶんの計算である。
    pub(crate) fn 層へ足して正規化した重みを返す(self, 塗る層: 地表材質の層, 加算値: f64) -> Self {
        正規化する前の層の重み::層ごとに求めて作る(|層| {
            let 重み = f64::from(self.層の重みを読む(層));
            if 層 == 塗る層 { (重み + 加算値).min(255.0) } else { 重み }
        })
        .合計255へ正規化する()
    }

    // @explain @coupled 岩の比率で、草・泥・砂の重みを (1 - 比率) 倍し、岩の重みを floor(比率 × 255) に置き換えて合計255へ正規化する。ブラウザ版の `急勾配の岩肌ベイク.ts` の1格子点ぶんの計算である。
    pub(crate) fn 岩の比率で岩へ寄せた重みを返す(self, 岩の比率: f64) -> Self {
        正規化する前の層の重み::層ごとに求めて作る(|層| match 層 {
            地表材質の層::岩 => (岩の比率 * 255.0).floor(),
            地表材質の層::草 | 地表材質の層::泥 | 地表材質の層::砂 => f64::from(self.層の重みを読む(層)) * (1.0 - 岩の比率),
        })
        .合計255へ正規化する()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 層の重みの生成Error {
    #[error("4つの層の重みの合計{合計}が255でない")]
    合計が255でない {
        合計: u16,
    },
}

impl M不変Data for 層の重みの生成Error {}
impl MValueObject for 層の重みの生成Error {}
