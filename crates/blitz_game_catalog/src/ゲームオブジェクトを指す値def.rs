//! @explain @purpose @coupled ゲームオブジェクトを指す値: エディターで結ぶ参照の欄が持つ値。今は同じファイルの中のゲームオブジェクトを指す選択肢だけを持つ。
//! 第9段階で、プレハブのインスタンスの識別子の列と、最後のファイルの中のゲームオブジェクトの識別子の組を指す選択肢を足す(判断2)。そのとき Copy を持てなくなるので、今も Copy を付けない。
//! 注意: この型の形を変えたら、プレハブの開発バージョンを上げる(契約B4)。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::ゲームオブジェクトの識別子の番号;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ゲームオブジェクトを指す値 {
    同じファイルの中(ゲームオブジェクトの識別子の番号),
}

impl M不変Data for ゲームオブジェクトを指す値 {}
impl MValueObject for ゲームオブジェクトを指す値 {}
