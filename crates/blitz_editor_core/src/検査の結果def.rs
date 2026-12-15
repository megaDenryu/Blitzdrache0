//! 編集ファイル1つの検査の結果。検査の対象のファイルの正本でも因果の入力でもなく、ファイルを外から見るために導いた値である。

use blitz_design::{MValueObject, M不変Data, M観測結果};

use crate::{検査した件数, 検査の指摘, 重大度};

/// 検査の観測結果とは、検査の指摘listと検査した件数の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 検査の観測結果<位置> {
    指摘list: Vec<検査の指摘<位置>>,
    検査した件数: 検査した件数,
}

impl<位置: MValueObject> M不変Data for 検査の観測結果<位置> {}
impl<位置: MValueObject> MValueObject for 検査の観測結果<位置> {}
impl<位置: MValueObject> M観測結果 for 検査の観測結果<位置> {}

impl<位置> 検査の観測結果<位置> {
    /// 指摘listと検査した件数から検査の観測結果を作る。
    pub fn from指摘listと検査した件数(指摘list: Vec<検査の指摘<位置>>, 検査した件数: 検査した件数) -> Self {
        Self { 指摘list, 検査した件数 }
    }

    /// 見つけた指摘list。
    pub fn 指摘list(&self) -> &[検査の指摘<位置>] {
        &self.指摘list
    }

    /// 検査した件数。
    pub fn 検査した件数(&self) -> 検査した件数 {
        self.検査した件数
    }

    /// 重大度が違反の指摘の件数。
    pub fn 違反の件数(&self) -> usize {
        self.指摘list.iter().filter(|指摘| 指摘.重大度() == 重大度::違反).count()
    }
}
