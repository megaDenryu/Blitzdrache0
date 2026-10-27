//! 変更の通知。ゲートウェイは WebSocket へ、接続した直後に起動の印を1回送り、その後は要求の受け手が返した編集ファイルの変更の通知を送る。
//! ブラウザは通知の版が手元の版と違えば、編集ファイルを取得し直す(設計正本の未決の項目の既定の案)。

use blitz_design::{MModelEvent, MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::{起動の印, 開いている編集ファイルの識別子の番号, 編集ファイルの版の番号};

/// 変更の通知とは、Web ゲートウェイが WebSocket で送る、接続した直後の起動の印か、編集ファイルの変更のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "種類")]
pub enum 変更の通知 {
    /// 接続した直後に1回送る、今の起動の印。
    接続した {
        /// 今の起動の印。
        起動の印: 起動の印,
    },
    /// 編集ファイルが開いた・作られた・変わった・保存された。
    編集ファイルが変わった(編集ファイルの変更の通知),
}

impl M不変Data for 変更の通知 {}
impl MModelEvent for 変更の通知 {}

/// 編集ファイルの変更の通知とは、編集ファイルが開いた・作られた・変わった・保存されたときに、要求の受け手が返す、起動の印・識別子・新しい版・保存済みかの組のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct 編集ファイルの変更の通知 {
    起動の印: 起動の印,
    識別子: 開いている編集ファイルの識別子の番号,
    版: 編集ファイルの版の番号,
    保存済みか: bool,
}

impl M不変Data for 編集ファイルの変更の通知 {}
impl MValueObject for 編集ファイルの変更の通知 {}
impl MModelEvent for 編集ファイルの変更の通知 {}

impl 編集ファイルの変更の通知 {
    pub(crate) fn new(起動の印: 起動の印, 識別子: 開いている編集ファイルの識別子の番号, 版: 編集ファイルの版の番号, 保存済みか: bool) -> Self {
        Self { 起動の印, 識別子, 版, 保存済みか }
    }

    /// 変わった編集ファイルの識別子の番号。
    pub fn 識別子(&self) -> 開いている編集ファイルの識別子の番号 {
        self.識別子
    }

    /// 変わった後の版の番号。
    pub fn 版(&self) -> 編集ファイルの版の番号 {
        self.版
    }
}
