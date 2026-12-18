//! @explain @purpose @see モデルの仮の形の世代番号: モデルの道具が仮の形(`モデルの仮の形`)を作り直すたびに1つ進める数の値。
//! 仮の形を当てた扱う形の鍵(`シーンビューで扱う形の鍵`)に入り、モデルの表示が前に揃えた形と同じ形かを比べるために使う。ドラッグのあいだはファイルを変えないので、ファイルの更新番号では仮の形が作り直されたかどうかを見分けられないためである。
//! 参照: `_doc/設計/モデル編集の道具の第2段/任務2bの設計.md` の「決めたこと3」と「単位の境目の契約」の1。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract モデルの仮の形の世代番号とは、モデルの道具が仮の形を作り直した回数に当たる、世代番号のことである。同じ番号の仮の形は同じ形である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct モデルの仮の形の世代番号(u64);

impl M不変Data for モデルの仮の形の世代番号 {}
impl MValueObject for モデルの仮の形の世代番号 {}

impl モデルの仮の形の世代番号 {
    pub fn 最初() -> Self {
        Self(0)
    }

    /// @explain @contract 仮の形を作り直すときの、1つ進めた世代番号。上限に達すると最初の番号へ戻るが、直前の世代番号と異なる点は変わらない。
    #[must_use]
    pub fn 次(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}
