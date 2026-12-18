//! @explain 取り込みの結果: glTF を取り込んで組んだ、確認を通ったプレハブのコマンドと、利用者へ知らせる列と、取り込んだ根のゲームオブジェクトの識別子。

use blitz_design::{MValueObject, M不変Data};
use blitz_prefab_editing_core::{ゲームオブジェクトの識別子, プレハブCommand};

use crate::取り込みの知らせ;

/// @explain @contract 取り込みの結果とは、glTF を取り込んで組んだ、プレハブの確認を通ったコマンドと、捨てた物・直した物・まとめた数の知らせの列と、取り込んだ根のゲームオブジェクトの識別子の組のことである。コマンドを当てるのは呼び出し側であり、当てた後に取り込んだ根を選ぶために根の識別子を読む。
#[derive(Debug, Clone, PartialEq)]
pub struct 取り込みの結果 {
    コマンド: プレハブCommand,
    知らせlist: Vec<取り込みの知らせ>,
    根: ゲームオブジェクトの識別子,
}

impl M不変Data for 取り込みの結果 {}
impl MValueObject for 取り込みの結果 {}

impl 取り込みの結果 {
    pub(crate) fn fromコマンドと知らせlistと根(コマンド: プレハブCommand, 知らせlist: Vec<取り込みの知らせ>, 根: ゲームオブジェクトの識別子) -> Self {
        Self { コマンド, 知らせlist, 根 }
    }

    /// @explain 確認を通ったプレハブのコマンド。取り消しのメニューの名前は「取り込む」である。
    pub fn コマンド(&self) -> &プレハブCommand {
        &self.コマンド
    }

    /// @explain 知らせの列。取り込めたときに、利用者へそのまま見せる。
    pub fn 知らせlist(&self) -> &[取り込みの知らせ] {
        &self.知らせlist
    }

    /// @explain 取り込んだ根のゲームオブジェクトの識別子。コマンドを当てた後に、呼び出し側が選ぶ。
    pub fn 根(&self) -> ゲームオブジェクトの識別子 {
        self.根
    }
}
