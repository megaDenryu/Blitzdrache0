//! 変更の通知。ゲートウェイは WebSocket へ、接続した直後に起動の印とつながった先のプロジェクトを1回送り、その後は要求の受け手が返した編集ファイルの変更の通知を送る。
//! ブラウザは通知の版が手元の版と違えば、編集ファイルを取得し直す(設計正本の未決の項目の既定の案)。
//! どちらの通知も、今の状態から組んだコピーであり、状態遷移で成立した事実を表す出来事ではない。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::{基準と保存の状態, 接続先のプロジェクト, 起動の印};

/// 変更の通知とは、Web ゲートウェイが WebSocket で送る、接続した直後の起動の印とつながった先のプロジェクトか、編集ファイルの変更のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(tag = "種類")]
pub enum 変更の通知 {
    /// 接続した直後に1回送る、今の起動の印と、つながった先のプロジェクト。
    接続した {
        /// 今の起動の印。
        起動の印: 起動の印,
        /// つながった先のプロジェクトの識別子と名前。
        プロジェクト: 接続先のプロジェクト,
    },
    /// 編集ファイルが開いた・作られた・変わった・保存された。
    編集ファイルが変わった(編集ファイルの変更の通知),
    /// 編集ファイルを集まりから外した。
    編集ファイルを閉じた(crate::編集ファイルを閉じた通知),
    /// 名前を付けて保存して保存先を替えた。種類が中身の書き換えを答えたときは、版も進む。
    保存先が替わった(crate::編集ファイルの保存先の通知),
}

impl M不変Data for 変更の通知 {}
impl MValueObject for 変更の通知 {}

/// 編集ファイルの変更の通知とは、編集ファイルが開いた・作られた・変わった・保存されたときに、要求の受け手が返す、その編集ファイルの基準と保存の状態(起動の印・識別子・新しい版・保存済みか)のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(as = "基準と保存の状態"))]
#[serde(transparent)]
pub struct 編集ファイルの変更の通知 {
    基準と保存の状態: 基準と保存の状態,
}

impl M不変Data for 編集ファイルの変更の通知 {}
impl MValueObject for 編集ファイルの変更の通知 {}

impl 編集ファイルの変更の通知 {
    pub(crate) fn new(基準と保存の状態: 基準と保存の状態) -> Self {
        Self { 基準と保存の状態 }
    }

    /// 変わった編集ファイルの基準と保存の状態。
    pub fn 基準と保存の状態(&self) -> &基準と保存の状態 {
        &self.基準と保存の状態
    }
}
