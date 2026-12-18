//! @proof 異常終了からの復旧の答え: 前の起動が残した自動保存のファイルを、戻すか捨てるかを聞く確認の画面への、利用者の答え。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 異常終了からの復旧の答え {
    /// @explain 自動保存のファイルの中身を、保存していない変更がある編集ファイルとして開き直す。
    戻す,
    /// @explain 自動保存のファイルを消す。
    捨てる,
}

impl M不変Data for 異常終了からの復旧の答え {}
impl MValueObject for 異常終了からの復旧の答え {}
