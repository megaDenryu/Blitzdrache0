//! @explain @see 仕様データの `保存できるファイル` の実装。保存の形(`保存の形def.rs`)の書き出しと読み込みの呼ぶ順だけを置く。
//! 型自身の生成と読み出しのメソッド(`仕様データdef.rs`)と分けるのは、トレイトの実装を1トレイトにつき1ファイルに置く規約(`.claude/規約/コード/分割.md` の「切り出しの根拠義務」の条1)に従うためである。

use blitz_editor_core::{保存できるファイル, 保存の内容};
use serde_json::Value;

use super::仕様データ;
use crate::仕様データのread_error::仕様データのreadError;
use crate::保存の形def::{to仕様シート配列のjson値, try_from保存の形の値};

impl 保存できるファイル for 仕様データ {
    type 保存の内容のreadError = 仕様データのreadError;
    type 使い回す符号化結果 = ();

    // @explain @purpose `{:#}` は `serde_json::to_string_pretty` と同じ整形器で書く。失敗する型を挟まないため、移植元のサーバーと同じバイト列を、失敗の経路を作らずに得られる。
    fn to保存の内容(&self) -> 保存の内容 {
        保存の内容::new(format!("{:#}", to仕様シート配列のjson値(self)).into_bytes())
    }

    fn try_from保存の内容(内容: &保存の内容) -> Result<Self, 仕様データのreadError> {
        let 値 = serde_json::from_slice::<Value>(内容.バイト列()).map_err(|理由| 仕様データのreadError::JSONとして読めない { 説明: 理由.to_string() })?;
        try_from保存の形の値(値)
    }
}
