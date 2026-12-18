//! @purpose 通信で運ぶ、開いている編集ファイルの識別子の番号。層3は番号から識別子を作るメソッドを出さないため、Web の契約は番号のまま受け、今の識別子の番号と比べる。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::開いている編集ファイルの識別子;
use serde::{Deserialize, Serialize};

/// @explain @contract 開いている編集ファイルの識別子の番号とは、ブラウザと Web の契約がやり取りする、開いている編集ファイルの識別子を表す番号のことである。同じ起動の同じ集まりの中でだけ比べる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(transparent)]
pub struct 開いている編集ファイルの識別子の番号(u64);

impl M不変Data for 開いている編集ファイルの識別子の番号 {}
impl MValueObject for 開いている編集ファイルの識別子の番号 {}

impl 開いている編集ファイルの識別子の番号 {
    /// @explain 通信で受けた番号を包む。ゲートウェイは URL の中の番号からこの値を作る。
    pub fn from番号(番号: u64) -> Self {
        Self(番号)
    }

    pub fn from識別子(識別子: &開いている編集ファイルの識別子) -> Self {
        Self(識別子.番号())
    }
}
