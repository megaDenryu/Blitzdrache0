//! @explain 声の有無Kind: 台詞の声のファイルが、声のフォルダーに有るか無いか分からないかの区分。

use blitz_design::{MValueObject, M不変Data};

/// @proof @contract 声の有無Kindとは、台詞の声のファイルが声のフォルダーに有るか、無いか、有るか無いかを調べられなかったかの、3つの区分のことである。ファイルの名前だけで決まり、中身は読まない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 声の有無Kind {
    /// @explain 台詞の識別子の名前の声のファイルがある。
    有る,
    /// @explain 台詞の識別子の名前の声のファイルが無い。声のフォルダーが無いときも、これである。
    無い,
    /// @explain 声のフォルダーの中身を並べられなかったので、有るか無いか分からない。
    分からない,
}

impl M不変Data for 声の有無Kind {}
impl MValueObject for 声の有無Kind {}
