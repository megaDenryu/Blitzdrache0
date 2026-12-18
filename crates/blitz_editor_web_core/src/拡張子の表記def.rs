//! @explain @purpose @see 通信で運ぶ、道具の拡張子の表記。シェルの「新しく作る」が、利用者が打った保存先の名前へこの拡張子を付ける。ブラウザに拡張子のコピーを持たせず、登録した道具の拡張子だけを運ぶ。
//! 参照: `_doc/設計/エディターのWeb配信基盤.md`「判断3の3: 道具は1段の拡張子で判定し、拡張子は道具に固有の語にする」。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::ファイルの拡張子;
use serde::{Deserialize, Serialize};

/// @explain 拡張子の表記とは、ブラウザと Web の契約がやり取りする、道具の編集ファイルの拡張子を点を除いて書いた文字列のことである。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(transparent)]
pub struct 拡張子の表記(String);

impl M不変Data for 拡張子の表記 {}
impl MValueObject for 拡張子の表記 {}

impl 拡張子の表記 {
    /// @explain 登録した道具の拡張子を、点を除いた表記にする。
    pub fn fromファイルの拡張子(拡張子: &ファイルの拡張子) -> Self {
        Self(拡張子.点を除いた表記())
    }
}
