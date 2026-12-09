//! 空でないList: 1件以上を持つ List と、失敗を1件以上の List で返す結果どうしを組にする関数。
//!
//! 失敗を List で返す関数が、失敗なのに List が空という状態を作れないようにするために使う。先頭を必ず持つので、空の List は作れない。

use blitz_design::{MValueObject, M不変Data};

/// 空でないListとは、先頭の要素と、残りの要素の List の組のことである。要素は1件以上ある。要素が不変な値のときだけ、この List も `M不変Data` と `MValueObject` を名乗る(要素が参照を持つ型のときは名乗らない)。先頭は `Box` で持つ。要素が大きくても、失敗の側に置く値が clippy の `result_large_err` の大きさを超えないようにするためである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 空でないList<要素> {
    先頭: Box<要素>,
    残り: Vec<要素>,
}

impl<要素: M不変Data> M不変Data for 空でないList<要素> {}
impl<要素: MValueObject> MValueObject for 空でないList<要素> {}

impl<要素> 空でないList<要素> {
    /// 要素の参照を先頭から順に返す。1件以上ある。
    pub fn iter要素(&self) -> impl Iterator<Item = &要素> {
        std::iter::once(&*self.先頭).chain(self.残り.iter())
    }

    // 要素1件だけの List を作る。
    pub(crate) fn from要素(先頭: 要素) -> Self {
        Self { 先頭: Box::new(先頭), 残り: Vec::new() }
    }

    // 要素を先頭から順に集めた List にする。要素が0件なら None を返す。
    pub(crate) fn from要素の列(要素の列: impl IntoIterator<Item = 要素>) -> Option<Self> {
        let mut 要素の列 = 要素の列.into_iter();
        let 先頭 = 要素の列.next()?;
        Some(Self {
            先頭: Box::new(先頭),
            残り: 要素の列.collect(),
        })
    }

    // 後ろへ別の List をつなげる。
    pub(crate) fn 連結する(mut self, 後ろ: Self) -> Self {
        self.残り.push(*後ろ.先頭);
        self.残り.extend(後ろ.残り);
        self
    }

    // 各要素を変換した、同じ順・同じ件数の List にする。
    pub(crate) fn into変換後のlist<新しい要素>(self, 変換: impl FnMut(要素) -> 新しい要素) -> 空でないList<新しい要素> {
        let mut 変換 = 変換;
        空でないList {
            先頭: Box::new(変換(*self.先頭)),
            残り: self.残り.into_iter().map(変換).collect(),
        }
    }
}

impl<要素> IntoIterator for 空でないList<要素> {
    type Item = 要素;
    type IntoIter = std::iter::Chain<std::iter::Once<要素>, std::vec::IntoIter<要素>>;

    fn into_iter(self) -> Self::IntoIter {
        std::iter::once(*self.先頭).chain(self.残り)
    }
}

// 2つの結果が両方成功なら成功の組を返す。失敗があれば、両方の失敗をつなげた1つの失敗を返す。失敗は必ず1件以上である。
pub(crate) fn try_組にして失敗を集める<左, 右, 失敗>(左: Result<左, 空でないList<失敗>>, 右: Result<右, 空でないList<失敗>>) -> Result<(左, 右), 空でないList<失敗>> {
    match (左, 右) {
        (Ok(左の値), Ok(右の値)) => Ok((左の値, 右の値)),
        (Ok(_), Err(失敗list)) | (Err(失敗list), Ok(_)) => Err(失敗list),
        (Err(左の失敗list), Err(右の失敗list)) => Err(左の失敗list.連結する(右の失敗list)),
    }
}

// 結果の列を、順番どおりの値の List にする。1つでも失敗があれば、全部の失敗を順番どおりにつなげた1つの失敗を返す。
pub(crate) fn try_結果を集める<値, 失敗>(結果の列: impl IntoIterator<Item = Result<値, 空でないList<失敗>>>) -> Result<Vec<値>, 空でないList<失敗>> {
    let mut 値list = Vec::new();
    let mut 失敗の集まり: Option<空でないList<失敗>> = None;
    for 結果 in 結果の列 {
        match 結果 {
            Ok(値) => 値list.push(値),
            Err(今回の失敗list) => {
                失敗の集まり = Some(match 失敗の集まり {
                    Some(これまでの失敗list) => これまでの失敗list.連結する(今回の失敗list),
                    None => 今回の失敗list,
                });
            }
        }
    }
    match 失敗の集まり {
        Some(失敗list) => Err(失敗list),
        None => Ok(値list),
    }
}
