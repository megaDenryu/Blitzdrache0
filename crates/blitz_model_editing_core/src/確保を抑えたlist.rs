//! @explain @purpose 確保を抑えたList: 要素が上限の数までなら配列に持ち、超えたら溢れたListに持つ列。属性やメッシュを作るたびに、要素の数だけ確保と解放をしないために使う。
//! 要素が上限を超えたときの格納先(`Vec` か、`Arc` で共有した列か)と配列の空きを埋める要素は、使う側が `溢れたList` を実装して決める。

use std::fmt::Debug;

use blitz_design::{MValueObject, M不変Data};

/// @explain 溢れたListとは、確保を抑えたListが、上限の数を超える要素を受け取ったときに、全部の要素を移して持つ格納先の型のことである。`Vec` にするか、`Arc` で共有した列にするかを、使う側が決める。
pub(crate) trait 溢れたList: Clone + Debug {
    /// @contract 列の要素。配列に並べて複製するので `Copy` である。
    type 要素: Copy + PartialEq + Debug;

    /// @contract 配列の空きを埋める要素。空きは読まれないので、どの値でもよい。
    fn 空きを埋める要素() -> Self::要素;

    fn from要素list(要素list: Vec<Self::要素>) -> Self;

    fn 要素list(&self) -> &[Self::要素];
}

/// @explain @contract 確保を抑えたListとは、要素を順に並べた列であり、要素が `上限` 個までなら配列に持ち、超えたら溢れたListに持つもののことである。
/// どちらの持ち方でも、読む側には同じ列(スライス)として見える。持ち方は要素の数だけで決まり、同じ列は同じ持ち方になる。
#[derive(Debug, Clone)]
pub(crate) enum 確保を抑えたList<列: 溢れたList, const 上限: usize> {
    配列に持つ { 要素list: [列::要素; 上限], 要素数: usize }, // 先頭から `要素数` 個だけが有効な要素。残りは空きを埋める要素
    溢れたListに持つ(列),                                     // 要素が上限より多い
}

impl<列: 溢れたList, const 上限: usize> M不変Data for 確保を抑えたList<列, 上限> {}
impl<列: 溢れたList, const 上限: usize> MValueObject for 確保を抑えたList<列, 上限> {}

impl<列: 溢れたList, const 上限: usize> PartialEq for 確保を抑えたList<列, 上限> {
    fn eq(&self, 他: &Self) -> bool {
        self.要素list() == 他.要素list()
    }
}

impl<列: 溢れたList, const 上限: usize> FromIterator<列::要素> for 確保を抑えたList<列, 上限> {
    // @explain 要素を順に受け取り、上限までは配列に格納し、上限を超える要素を受け取ったらすべてを `Vec` へ移して溢れたListに持つ。
    fn from_iter<I: IntoIterator<Item = 列::要素>>(要素iter: I) -> Self {
        let mut 要素list = [列::空きを埋める要素(); 上限];
        let mut 要素数 = 0;
        let mut 要素iter = 要素iter.into_iter();
        while let Some(要素) = 要素iter.next() {
            let Some(空き) = 要素list.get_mut(要素数) else {
                let mut 確保した列 = Vec::with_capacity(上限 * 2);
                確保した列.extend_from_slice(&要素list);
                確保した列.push(要素);
                確保した列.extend(要素iter);
                return Self::溢れたListに持つ(列::from要素list(確保した列));
            };
            *空き = 要素;
            要素数 += 1;
        }
        Self::配列に持つ { 要素list, 要素数 }
    }
}

impl<列: 溢れたList, const 上限: usize> 確保を抑えたList<列, 上限> {
    pub(crate) fn 要素list(&self) -> &[列::要素] {
        match self {
            Self::配列に持つ { 要素list, 要素数 } => &要素list[..*要素数],
            Self::溢れたListに持つ(列) => 列.要素list(),
        }
    }
}
