//! @explain @contract @coupled @see ゲームオブジェクトの識別子の番号: ファイルの中のゲームオブジェクト1つを指す番号。プレハブが発行する識別子の番号と同じ値を持つ。
//! このクレートはプレハブのコアを知らないので、番号を u32 で持つ。プレハブのコアの `ゲームオブジェクトの識別子` との変換は、プレハブのコアが行う。
//! 注意: この型の形を変えたら、プレハブの開発バージョンを上げる(契約B4)。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断2。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

/// @explain ゲームオブジェクトの識別子の番号とは、ファイルが発行した、ファイルの中のゲームオブジェクト1つを指す番号のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ゲームオブジェクトの識別子の番号(u32);

impl M不変Data for ゲームオブジェクトの識別子の番号 {}
impl MValueObject for ゲームオブジェクトの識別子の番号 {}
impl MEntityIdentifier for ゲームオブジェクトの識別子の番号 {}

impl ゲームオブジェクトの識別子の番号 {
    pub const fn from番号(番号: u32) -> Self {
        Self(番号)
    }

    pub const fn 番号(&self) -> u32 {
        self.0
    }
}
