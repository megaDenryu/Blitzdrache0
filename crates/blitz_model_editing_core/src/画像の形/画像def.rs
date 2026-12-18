//! @explain @contract @see 画像: 寸法と、画像を一辺64画素の格子で切った区画の `Arc` の列の組。
//! 区画の `Arc` を、履歴・GPU への転送・保存の符号化の使い回し・自動保存が共有し、区画の `Arc` が同じなら中身も同じ、という約束で差分を見分ける。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断1・判断2・判断12。

use std::fmt;
use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::画像の復号::try_parse符号化したバイト列;
use super::{区画の位置, 書き換える区画Map, 画像の区画, 画像の寸法, 画像の復号Error, 画素の色, 行順の画素};

/// @explain @contract 画像とは、寸法と、画像を一辺64画素の格子で切った区画の `Arc` の列の組のことである。列は行を優先し、同じ行の中では列が並ぶ順(行優先)である。
/// 複製しても区画の `Arc` を共有するだけで、画素はコピーしない。2つの画像は、寸法が等しく、同じ位置の区画がどれも同じ `Arc` か同じ中身なら等しい。
#[derive(Clone)]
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

/// @purpose 区画の列は出さず、寸法と区画の数だけを出す。4096四方の画像は区画を4096個持ち、エラーやログに全部が出力されると読めないためである。
impl fmt::Debug for 画像 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        書き先.debug_struct("画像").field("寸法", &self.寸法).field("区画の数", &self.区画list.len()).finish()
    }
}

impl 画像 {
    /// @explain @purpose 全部の画素を1つの色にした画像を作る。同じ寸法の区画は1つの `Arc` を共有する。空の画像から塗り始めるときに使う。
    pub fn from一色(寸法: 画像の寸法, 色: 画素の色) -> Self {
        let mut 作った区画list = Vec::new();
        let 区画list = Self::iter格子の位置(寸法).map(|位置| 一色の区画を寸法ごとに共有して作る(&mut 作った区画list, calc区画の寸法(寸法, 位置), 色)).collect();
        Self { 寸法, 区画list }
    }

    /// @explain @contract @external PNG か JPEG のバイト列を復号して画像を作る。データの先頭から寸法だけを読み、幅か高さが上限を超えれば、復号せずに断る。
    /// 16ビット・パレット・グレースケールの画素は8ビットの RGBA へ直す。JPEG の EXIF の向き(スマホの写真の縦と横の回転・反転)を反映した画素で作る。色の情報(ICC)は読まず、8ビットの値を sRGB で符号化した値として扱う。
    pub fn try_from符号化したバイト列(バイト列: &[u8]) -> Result<Self, 画像の復号Error> {
        Ok(Self::from行順の画素(&try_parse符号化したバイト列(バイト列)?))
    }

    pub fn 寸法(&self) -> 画像の寸法 {
        self.寸法
    }

    /// @explain @contract 格子の中の位置の区画。位置が格子の外なら None を返す。
    pub fn find区画(&self, 位置: 区画の位置) -> Option<&Arc<画像の区画>> {
        self.find添字(位置).map(|添字| &self.区画list[添字])
    }

    /// @explain @contract 格子の中の位置の区画が持つべき寸法。右端と下端の区画は画像の中に収まる大きさである。位置が格子の外なら None を返す。
    pub fn find区画の寸法(&self, 位置: 区画の位置) -> Option<画像の寸法> {
        self.find添字(位置).map(|_| calc区画の寸法(self.寸法, 位置))
    }

    /// @explain 区画を、行を優先して列の昇順(行優先)に、位置とともに順に取り出す。
    pub fn iter区画(&self) -> impl Iterator<Item = (区画の位置, &Arc<画像の区画>)> {
        Self::iter格子の位置(self.寸法).zip(self.区画list.iter())
    }

    // @explain @contract 書き換える区画の `Arc` を差し替えた画像。ほかの区画の `Arc` は共有し、画素をコピーしない。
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

    // @purpose 寸法の画像を切る格子の位置と、その位置の区画が持つべき寸法を、区画が並ぶ順(行優先)に取り出す。保存の形から区画の列を読むときに、読んだ区画の数と寸法を確認するために使う。
    pub(crate) fn iter格子の位置と区画の寸法(寸法: 画像の寸法) -> impl Iterator<Item = (区画の位置, 画像の寸法)> {
        Self::iter格子の位置(寸法).map(move |位置| (位置, calc区画の寸法(寸法, 位置)))
    }

    // @explain @contract 寸法と、格子の位置の順(行優先)に並べた区画の列から画像を作る。保存の形から読むときに使う。
    // 前提: 区画の列は `iter格子の位置と区画の寸法` と同じ数と順であり、各区画の寸法はその位置の区画の寸法である。読む側が確認してから渡す。
    pub(crate) fn from寸法と区画list(寸法: 画像の寸法, 区画list: Vec<Arc<画像の区画>>) -> Self {
        assert_eq!(区画list.len(), Self::iter格子の位置(寸法).count(), "区画の数は格子の位置の数と等しいはずである(読む側の確認が破れた)");
        Self { 寸法, 区画list }
    }

    // @explain 画像全体の行順の画素を、格子の位置ごとに区画へ切って画像を作る。
    fn from行順の画素(画素: &行順の画素) -> Self {
        let 寸法 = 画素.寸法();
        let 区画list = Self::iter格子の位置(寸法).map(|位置| Arc::new(画素.to区画(位置, calc区画の寸法(寸法, 位置)))).collect();
        Self { 寸法, 区画list }
    }

    // @explain @contract 格子の中の位置の、区画の列の中の添字。格子の外なら None を返す。
    fn find添字(&self, 位置: 区画の位置) -> Option<usize> {
        let (列の数, 行の数) = calc格子の列と行の数(self.寸法);
        (位置.列() < 列の数 && 位置.行() < 行の数).then(|| usize::from(位置.行()) * usize::from(列の数) + usize::from(位置.列()))
    }

    // @explain 格子の位置を、行を優先して列の昇順(行優先)に並べる。
    fn iter格子の位置(寸法: 画像の寸法) -> impl Iterator<Item = 区画の位置> {
        let (列の数, 行の数) = calc格子の列と行の数(寸法);
        (0..行の数).flat_map(move |行| (0..列の数).map(move |列| 区画の位置::default().with列(列).with行(行)))
    }
}

// @explain @proof 1つの色の区画を、寸法が同じなら作った区画の `Arc` を共有して返し、無ければ作って作った区画の列へ足す。格子の区画の寸法は、中・右端・下端・右下の隅の高々4通りなので、列は高々4個である。
fn 一色の区画を寸法ごとに共有して作る(作った区画list: &mut Vec<Arc<画像の区画>>, 区画の寸法: 画像の寸法, 色: 画素の色) -> Arc<画像の区画> {
    if let Some(作った区画) = 作った区画list.iter().find(|作った区画| 作った区画.寸法() == 区画の寸法) {
        return Arc::clone(作った区画);
    }
    let 画素 = 色.成分().repeat(区画の寸法.calc画素のバイト数() / 4).into_boxed_slice();
    let 区画 = Arc::new(画像の区画::from画像の中で切った寸法と画素(区画の寸法, 画素));
    作った区画list.push(Arc::clone(&区画));
    区画
}

// @explain 画像の寸法を一辺64画素の格子で切ったときの、列の数と行の数。
fn calc格子の列と行の数(寸法: 画像の寸法) -> (u16, u16) {
    (寸法.幅().div_ceil(画像の区画::一辺の画素の数), 寸法.高さ().div_ceil(画像の区画::一辺の画素の数))
}

// @explain @contract 格子の中の位置の区画の寸法。右端と下端の区画は画像の中に収まる大きさに切る。前提: 位置は格子の中にある。
fn calc区画の寸法(寸法: 画像の寸法, 位置: 区画の位置) -> 画像の寸法 {
    let 一辺 = 画像の区画::一辺の画素の数;
    let 幅 = (寸法.幅() - 位置.列() * 一辺).min(一辺);
    let 高さ = (寸法.高さ() - 位置.行() * 一辺).min(一辺);
    match 画像の寸法::default().try_with幅(u32::from(幅)).and_then(|寸法| 寸法.try_with高さ(u32::from(高さ))) {
        Ok(区画の寸法) => 区画の寸法,
        Err(理由) => panic!("格子の中の区画の幅と高さは1以上64以下であるはずである(破れたのはバグである): {理由}"),
    }
}
