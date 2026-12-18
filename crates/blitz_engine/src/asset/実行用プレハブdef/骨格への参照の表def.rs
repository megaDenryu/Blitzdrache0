//! @explain @contract 実行用プレハブが指す骨格のファイルごとの骨格への参照を、表記が重ならない表として持つ。

use std::collections::HashSet;

use super::{プレハブの生成Error, 骨格の添字, 骨格への参照};

/// @explain @contract 骨格への参照の表とは、実行用プレハブが指す骨格のファイルごとの骨格への参照の列のことである。
/// 各項目が指す骨格のファイルの `アセットの識別子の表記` は重複しない。空でもよい。スキンの形は、この表の添字で自分の骨格を指す。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct 骨格への参照の表 {
    参照の列: Vec<骨格への参照>,
}

impl 骨格への参照の表 {
    pub fn try_new(参照の列: Vec<骨格への参照>) -> Result<Self, プレハブの生成Error> {
        let mut 出現済みの表記set = HashSet::new();
        for 参照 in &参照の列 {
            if !出現済みの表記set.insert(参照.表記().as_str()) {
                return Err(プレハブの生成Error::骨格への参照の表記が重なる(参照.表記().clone()));
            }
        }
        Ok(Self { 参照の列 })
    }

    pub fn 参照の列(&self) -> &[骨格への参照] {
        &self.参照の列
    }

    pub fn find(&self, 添字: 骨格の添字) -> Option<&骨格への参照> {
        self.参照の列.get(添字.添字())
    }
}
