//! 旧クライアントのシート配列と、変更箇所だけを送るオブジェクトを受け付ける。

use blitz_spec_editing_core::{仕様データの置き換えCommand, 仕様データの部分変更, 仕様行の差し替え};
use serde::Deserialize;

use crate::仕様データの素データ;

/// 仕様編集のコマンドの通信の形。
#[derive(Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(untagged, deny_unknown_fields)]
pub enum 仕様編集のコマンド素データ {
    /// 従来の全体置換。
    全体(仕様データの素データ),
    /// 行を差し替え、自動 ID を振り直す。
    行 {
        /// 対象と、差し替える範囲と挿入する行。
        #[cfg_attr(feature = "typescript", ts(type = "{ シート位置: number; バリアント位置: number; 開始: number; 削除数: number; 挿入: 仕様バリアント素データ['rows'] }"))]
        行の差し替え: 仕様行の差し替え,
    },
    /// 個々の変更は列の順に当たり、結果は一度に確定する。
    部分 {
        /// 変更箇所と新しい値。
        #[cfg_attr(
            feature = "typescript",
            ts(
                type = "Array<{ 種類: '欄を置く'; 経路: (number | string)[]; キー: string; 値: unknown } | { 種類: '欄を消す'; 経路: (number | string)[]; キー: string } | { 種類: '配列を差し替える'; 経路: (number | string)[]; 開始: number; 削除数: number; 挿入: unknown[] }>"
            )
        )]
        部分変更: Vec<仕様データの部分変更>,
    },
}

impl 仕様編集のコマンド素データ {
    pub(crate) fn intoコマンド(self) -> 仕様データの置き換えCommand {
        match self {
            Self::行 { 行の差し替え } => 仕様データの置き換えCommand::行を差し替える(行の差し替え),
            Self::全体(素データ) => 仕様データの置き換えCommand::new(素データ.into仕様データ()),
            Self::部分 { 部分変更 } => 仕様データの置き換えCommand::部分を変える(部分変更),
        }
    }
}
