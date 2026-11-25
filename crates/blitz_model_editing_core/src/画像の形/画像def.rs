//! 画像: 寸法と、画像を一辺64画素の格子で切った区画の `Arc` の列の組。
//! 区画の `Arc` を、履歴・GPU への転送・保存の符号化の使い回し・自動保存が共有し、区画の `Arc` が同じなら中身も同じ、という約束で違いを求める。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断1・判断2・判断12。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::画像の復号::try_calc復号した寸法と画素;
use super::{区画の位置, 書き換える区画Map, 画像の区画, 画像の復号Error, 画像の寸法};

/// 画像とは、寸法と、画像を一辺64画素の格子で切った区画の `Arc` の列の組のことである。列は行が外、列が内の順である。
/// 複製しても区画の `Arc` を共有するだけで、画素は写さない。2つの画像は、寸法が等しく、同じ位置の区画がどれも同じ `Arc` か同じ中身なら等しい。
#[derive(Debug, Clone)]
pub struct 画像 {
    寸法: 画像の寸法,
    区画list: Vec<Arc<画像の区画>>,
}

impl M不変Data for 画像 {}
impl MValueObject for 画像 {}

impl PartialEq for 画像 {
    fn eq(&self, 他: &Self) -> bool {
        self.寸法 == 他.寸法 && self.区画list.iter().zip(&他.区画list).all(|(区画, 他の区画)| Arc::ptr_eq(区画, 他の区画) || 区画 == 他の区画)
    }
}

impl 画像 {
    /// 全部の画素を1つの色(RGBA8。色の成分は sRGB で符号化した値)にした画像を作る。同じ寸法の区画は1つの `Arc` を共有する。空の画像から塗り始めるときに使う。
    pub fn from一色(寸法: 画像の寸法, 色: [u8; 4]) -> Self {
        let mut 作った区画list: Vec<Arc<画像の区画>> = Vec::new();
        let 区画list = Self::iter格子の位置(寸法)
            .map(|位置| {
                let 区画の寸法 = calc区画の寸法(寸法, 位置);
                if let Some(作った区画) = 作った区画list.iter().find(|作った区画| 作った区画.寸法() == 区画の寸法) {
                    return Arc::clone(作った区画);
                }
                let 画素 = 色.repeat(区画の寸法.calc画素のバイト数() / 4).into_boxed_slice();
                let 区画 = Arc::new(from正しい寸法と画素(区画の寸法, 画素));
                作った区画list.push(Arc::clone(&区画));
                区画
            })
            .collect();
        Self { 寸法, 区画list }
    }

    /// PNG か JPEG のバイト列を復号して画像を作る。ファイルの頭から寸法だけを読み、幅か高さが上限を超えれば、復号せずに断る。
    /// 16ビット・パレット・灰色の画素は8ビットの RGBA へ直す。色の情報(ICC)は読まず、8ビットの値を sRGB で符号化した値として扱う。
    pub fn try_from符号化したバイト列(バイト列: &[u8]) -> Result<Self, 画像の復号Error> {
        let (寸法, 画素) = try_calc復号した寸法と画素(バイト列)?;
        Ok(Self::from行順の画素(寸法, &画素))
    }

    /// 画像の寸法。
    pub fn 寸法(&self) -> 画像の寸法 {
        self.寸法
    }

    /// 格子の中の位置の区画。位置が格子の外なら None を返す。
    pub fn find区画(&self, 位置: 区画の位置) -> Option<&Arc<画像の区画>> {
        self.find添字(位置).map(|添字| &self.区画list[添字])
    }

    /// 格子の中の位置の区画が持つべき寸法。右端と下端の区画は画像の中に収まる大きさである。位置が格子の外なら None を返す。
    pub fn find区画の寸法(&self, 位置: 区画の位置) -> Option<画像の寸法> {
        self.find添字(位置).map(|_| calc区画の寸法(self.寸法, 位置))
    }

    /// 区画を、行が外・列が内の順に、位置とともに並べる。
    pub fn iter区画(&self) -> impl Iterator<Item = (区画の位置, &Arc<画像の区画>)> {
        Self::iter格子の位置(self.寸法).zip(self.区画list.iter())
    }

    // 書き換える区画の `Arc` を差し替えた画像。ほかの区画の `Arc` は共有し、画素を写さない。
    // 前提: 書き換える区画は、この画像に対して確認を通った(位置が格子の中にあり、寸法が位置に合う)ものである。
    #[must_use]
    pub(crate) fn with区画を差し替えた(&self, 書き換える区画: &書き換える区画Map) -> Self {
        let mut 区画list = self.区画list.clone();
        for (位置, 区画) in 書き換える区画.iter区画() {
            match self.find添字(位置) {
                Some(添字) => 区画list[添字] = Arc::clone(区画),
                None => panic!("確認を通った区画の位置(列{}・行{})は格子の中にあるはずである(破れたのはバグである)", 位置.列(), 位置.行()),
            }
        }
        Self { 寸法: self.寸法, 区画list }
    }

    // 行順に並べた画像全体の RGBA8 の画素を、区画に切って画像を作る。前提: 画素のバイト数は寸法に合っている。
    fn from行順の画素(寸法: 画像の寸法, 画素: &[u8]) -> Self {
        let 一行のバイト数 = usize::from(寸法.幅()) * 4;
        let 区画list = Self::iter格子の位置(寸法)
            .map(|位置| {
                let 区画の寸法 = calc区画の寸法(寸法, 位置);
                let 左のバイト = usize::from(位置.列()) * usize::from(画像の区画::一辺の画素の数) * 4;
                let 上の行 = usize::from(位置.行()) * usize::from(画像の区画::一辺の画素の数);
                let 区画の一行のバイト数 = usize::from(区画の寸法.幅()) * 4;
                let mut 区画の画素 = Vec::with_capacity(区画の寸法.calc画素のバイト数());
                for 行 in 上の行..上の行 + usize::from(区画の寸法.高さ()) {
                    let 行の始まり = 行 * 一行のバイト数 + 左のバイト;
                    区画の画素.extend_from_slice(&画素[行の始まり..行の始まり + 区画の一行のバイト数]);
                }
                Arc::new(from正しい寸法と画素(区画の寸法, 区画の画素.into_boxed_slice()))
            })
            .collect();
        Self { 寸法, 区画list }
    }

    // 格子の中の位置の、区画の列の中の添字。格子の外なら None を返す。
    fn find添字(&self, 位置: 区画の位置) -> Option<usize> {
        let (列の数, 行の数) = calc格子の列と行の数(self.寸法);
        (位置.列() < 列の数 && 位置.行() < 行の数).then(|| usize::from(位置.行()) * usize::from(列の数) + usize::from(位置.列()))
    }

    // 格子の位置を、行が外・列が内の順に並べる。
    fn iter格子の位置(寸法: 画像の寸法) -> impl Iterator<Item = 区画の位置> {
        let (列の数, 行の数) = calc格子の列と行の数(寸法);
        (0..行の数).flat_map(move |行| (0..列の数).map(move |列| 区画の位置::default().with列(列).with行(行)))
    }
}

// 画像の寸法を一辺64画素の格子で切ったときの、列の数と行の数。
fn calc格子の列と行の数(寸法: 画像の寸法) -> (u16, u16) {
    (寸法.幅().div_ceil(画像の区画::一辺の画素の数), 寸法.高さ().div_ceil(画像の区画::一辺の画素の数))
}

// 格子の中の位置の区画の寸法。右端と下端の区画は画像の中に収まる大きさに切る。前提: 位置は格子の中にある。
fn calc区画の寸法(寸法: 画像の寸法, 位置: 区画の位置) -> 画像の寸法 {
    let 一辺 = 画像の区画::一辺の画素の数;
    let 幅 = (寸法.幅() - 位置.列() * 一辺).min(一辺);
    let 高さ = (寸法.高さ() - 位置.行() * 一辺).min(一辺);
    match 画像の寸法::default().try_with幅(u32::from(幅)).and_then(|寸法| 寸法.try_with高さ(u32::from(高さ))) {
        Ok(区画の寸法) => 区画の寸法,
        Err(理由) => panic!("格子の中の区画の幅と高さは1以上64以下であるはずである(破れたのはバグである): {理由}"),
    }
}

// 寸法から作った画素の並びで区画を作る。前提: 寸法は区画の一辺以下であり、画素のバイト数は寸法に合っている。
fn from正しい寸法と画素(寸法: 画像の寸法, 画素: Box<[u8]>) -> 画像の区画 {
    match 画像の区画::try_from寸法と画素(寸法, 画素) {
        Ok(区画) => 区画,
        Err(理由) => panic!("画像の中で切った区画は寸法と画素が合うはずである(破れたのはバグである): {理由}"),
    }
}
