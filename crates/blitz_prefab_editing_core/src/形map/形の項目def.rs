//! @proof @coupled @explain @see 形の項目: 形Mapの1項目。名前と、`Arc` で持つ形と、形ごとの更新番号を持つ。
//! モデル編集のコアのトレイト `形の書き換えの当て先` をこの型に実装し、形を書き換えたときに更新番号を進める所をここ1か所にまとめる。形のコマンドの適用とその取り消しは、どれもこの実装を通る。形を形Mapへ入れるときの番号は形Mapが発行する。
//! 参照: `_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md` の契約1。

use std::borrow::Borrow;
use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{形, 形の書き換え, 形の書き換えの当て先};

use super::{共有される形, 形の更新番号};
use crate::形の名前;

/// @proof 形の項目とは、形Mapの1項目として持つ、形の名前と、形と、形ごとの更新番号の組のことである。2つの項目は、名前と形が等しければ等しい(更新番号は変わったかを見分けるための番号であり、中身ではない)。
#[derive(Debug, Clone)]
pub struct 形の項目 {
    名前: 形の名前,
    形: Arc<共有される形>,
    更新番号: 形の更新番号,
}

impl M不変Data for 形の項目 {}
impl MValueObject for 形の項目 {}

impl PartialEq for 形の項目 {
    fn eq(&self, 他: &Self) -> bool {
        self.名前 == 他.名前 && (Arc::ptr_eq(&self.形, &他.形) || self.形.形() == 他.形.形())
    }
}

impl Borrow<形> for 形の項目 {
    fn borrow(&self) -> &形 {
        self.形.形()
    }
}

impl 形の書き換えの当て先 for 形の項目 {
    // @explain @contract 形を書き換え、更新番号を次へ進める。取り消しの書き換えを適用するときも進める。
    fn apply形の書き換え(self, 書き換え: 形の書き換え) -> (Self, 形の書き換え) {
        let (形, 逆の書き換え) = 共有される形::into書き換え用の形(self.形).apply書き換え(書き換え);
        let 項目 = Self {
            名前: self.名前,
            形: Arc::new(共有される形::from形(形)),
            更新番号: self.更新番号.次(),
        };
        (項目, 逆の書き換え)
    }
}

impl 形の項目 {
    // @explain @purpose 名前と形から、更新番号を0にした項目を作る。新しいプレハブの形と、ファイルから読んだ形に使う。
    pub(crate) fn from名前と形(名前: 形の名前, 形: Arc<共有される形>) -> Self {
        Self::from名前と形と更新番号(名前, 形, 形の更新番号::default())
    }

    // @explain 名前と形と、形Mapが発行した更新番号から項目を作る。
    pub(crate) fn from名前と形と更新番号(名前: 形の名前, 形: Arc<共有される形>, 更新番号: 形の更新番号) -> Self {
        Self { 名前, 形, 更新番号 }
    }

    // @explain @purpose 名前と、形を共有する `Arc` へ分ける。形Mapから消した形を、取り消しで入れ直すために使う。
    pub(crate) fn into名前と共有する形(self) -> (形の名前, Arc<共有される形>) {
        (self.名前, self.形)
    }

    pub fn 名前(&self) -> &形の名前 {
        &self.名前
    }

    pub fn 形(&self) -> &形 {
        self.形.形()
    }

    /// @purpose 形を共有する `Arc`。部分木を複製するときに、形を複製せずに同じ形を持たせるために使う。
    pub fn 共有する形(&self) -> &Arc<共有される形> {
        &self.形
    }

    pub fn 更新番号(&self) -> 形の更新番号 {
        self.更新番号
    }

    // @explain @contract 名前だけを置き換えた項目。形と更新番号は変えない(形の中身が変わらないため)。
    #[must_use]
    pub(crate) fn with名前(self, 名前: 形の名前) -> Self {
        Self { 名前, ..self }
    }
}
