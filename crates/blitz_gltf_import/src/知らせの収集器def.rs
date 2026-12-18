//! @explain 知らせの収集器: 取り込みの途中で出る知らせを集め、数えて知らせる種類は数を足していき、最後に知らせの列にする。

use blitz_model_editing_core::利用者が付ける名前の生成Error;

use crate::取り込みの知らせ;
use crate::名前の直し::try_規則に合わせて作る;

// @explain 直した名前の例として、元の名前を先頭から何文字まで残すか。
const 例の文字数の上限: usize = 40;

/// @explain 知らせの収集器とは、取り込みの途中で出る知らせを集める可変の作業用の値のことである。数を足す種類(まとめた頂点・捨てた面・捨てたプリミティブ・直した名前)は、最後に1つの知らせにする。
#[derive(Debug, Clone, Default)]
pub(crate) struct 知らせの収集器 {
    知らせlist: Vec<取り込みの知らせ>,
    まとめた頂点の数: usize,
    同じ頂点を2回使う面の数: usize,
    面積が0の面の数: usize,
    捨てたプリミティブの数: usize,
    直した名前の数: usize,
    直した名前の例: Option<String>,
}

impl 知らせの収集器 {
    pub(crate) fn 知らせを足す(&mut self, 知らせ: 取り込みの知らせ) {
        self.知らせlist.push(知らせ);
    }

    /// @explain 同じ知らせがまだ無いときだけ、知らせを列の最後へ足す。
    pub(crate) fn 一度だけ知らせを足す(&mut self, 知らせ: 取り込みの知らせ) {
        if !self.知らせlist.contains(&知らせ) {
            self.知らせlist.push(知らせ);
        }
    }

    pub(crate) fn まとめた頂点の数を足す(&mut self, 数: usize) {
        self.まとめた頂点の数 += 数;
    }

    /// @explain まとめた後に同じ頂点を2回使う三角形として捨てた数を足す。
    pub(crate) fn 同じ頂点を2回使う面の数を足す(&mut self, 数: usize) {
        self.同じ頂点を2回使う面の数 += 数;
    }

    /// @explain 面積が0の三角形として捨てた数を足す。
    pub(crate) fn 面積が0の面の数を足す(&mut self, 数: usize) {
        self.面積が0の面の数 += 数;
    }

    pub(crate) fn 捨てたプリミティブの数を足す(&mut self, 数: usize) {
        self.捨てたプリミティブの数 += 数;
    }

    /// @explain 元の名前を規則に合わせて名前を作り、直したときは数に足す。
    pub(crate) fn try_名前を作る<T>(&mut self, 元の名前: Option<&str>, 代わりの名前: &str, 作る: fn(&str) -> Result<T, 利用者が付ける名前の生成Error>) -> Result<T, 利用者が付ける名前の生成Error> {
        let (名前, 直す前の名前) = try_規則に合わせて作る(元の名前, 代わりの名前, 作る)?;
        if let Some(元) = 直す前の名前 {
            self.直した名前の数 += 1;
            if self.直した名前の例.is_none() {
                self.直した名前の例 = Some(元.chars().take(例の文字数の上限).collect());
            }
        }
        Ok(名前)
    }

    /// @explain 集めた知らせと、数を足した種類の知らせを、1つの列にして返す。
    pub(crate) fn into知らせlist(self) -> Vec<取り込みの知らせ> {
        let mut 知らせlist = self.知らせlist;
        if self.まとめた頂点の数 > 0 {
            知らせlist.push(取り込みの知らせ::頂点をまとめた { 数: self.まとめた頂点の数 });
        }
        if self.同じ頂点を2回使う面の数 > 0 {
            知らせlist.push(取り込みの知らせ::同じ頂点を2回使う面を捨てた { 数: self.同じ頂点を2回使う面の数 });
        }
        if self.面積が0の面の数 > 0 {
            知らせlist.push(取り込みの知らせ::面積が0の面を捨てた { 数: self.面積が0の面の数 });
        }
        if self.捨てたプリミティブの数 > 0 {
            知らせlist.push(取り込みの知らせ::点と線のプリミティブを捨てた { 数: self.捨てたプリミティブの数 });
        }
        if let Some(例) = self.直した名前の例 {
            知らせlist.push(取り込みの知らせ::名前を直した { 数: self.直した名前の数, 例 });
        }
        知らせlist
    }
}
