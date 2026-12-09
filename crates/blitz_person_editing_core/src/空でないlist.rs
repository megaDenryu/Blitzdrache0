//! 空でないList: 1件以上を持つ List と、失敗を1件以上の List で返す結果どうしを組にする関数。
//!
//! 失敗を List で返す関数が、失敗なのに List が空という状態を作れないようにするために使う。先頭を必ず持つので、空の List は作れない。

/// 空でないListとは、先頭の要素と、残りの要素の List の組のことである。要素は1件以上ある。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 空でないList<要素> {
    先頭: 要素,
    残り: Vec<要素>,
}

impl<要素> 空でないList<要素> {
    // 要素1件だけの List を作る。
    pub(crate) fn from要素(先頭: 要素) -> Self {
        Self { 先頭, 残り: Vec::new() }
    }

    // 後ろへ別の List をつなげる。
    pub(crate) fn 連結(mut self, 後ろ: Self) -> Self {
        self.残り.push(後ろ.先頭);
        self.残り.extend(後ろ.残り);
        self
    }

    // 各要素を変換した、同じ順・同じ件数の List にする。
    pub(crate) fn into変換したList<新しい要素>(self, 変換: impl FnMut(要素) -> 新しい要素) -> 空でないList<新しい要素> {
        let mut 変換 = 変換;
        空でないList {
            先頭: 変換(self.先頭),
            残り: self.残り.into_iter().map(変換).collect(),
        }
    }
}

impl<要素> IntoIterator for 空でないList<要素> {
    type Item = 要素;
    type IntoIter = std::iter::Chain<std::iter::Once<要素>, std::vec::IntoIter<要素>>;

    fn into_iter(self) -> Self::IntoIter {
        std::iter::once(self.先頭).chain(self.残り)
    }
}

// 2つの結果が両方成功なら成功の組を返す。失敗があれば、両方の失敗をつなげた1つの失敗を返す。失敗は必ず1件以上である。
pub(crate) fn try_組にして失敗を集める<左, 右, 失敗>(左: Result<左, 空でないList<失敗>>, 右: Result<右, 空でないList<失敗>>) -> Result<(左, 右), 空でないList<失敗>> {
    match (左, 右) {
        (Ok(左の値), Ok(右の値)) => Ok((左の値, 右の値)),
        (Ok(_), Err(失敗list)) | (Err(失敗list), Ok(_)) => Err(失敗list),
        (Err(左の失敗list), Err(右の失敗list)) => Err(左の失敗list.連結(右の失敗list)),
    }
}

// 結果の列を、順番どおりの値の List にする。1つでも失敗があれば、全部の失敗を順番どおりにつなげた1つの失敗を返す。
pub(crate) fn try_全部集める<値, 失敗>(結果の列: impl IntoIterator<Item = Result<値, 空でないList<失敗>>>) -> Result<Vec<値>, 空でないList<失敗>> {
    結果の列.into_iter().fold(Ok(Vec::new()), |積, 次| {
        try_組にして失敗を集める(積, 次).map(|(mut 値list, 値)| {
            値list.push(値);
            値list
        })
    })
}
