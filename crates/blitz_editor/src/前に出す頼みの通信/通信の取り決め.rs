//! 前に出す頼みと返事が共有する、1行のJSONの通信の取り決め。読める版の範囲(定数1つ)と、版を確かめてから読む手続きと、改行を付けて書く手続きを持つ。
//! 頼みと返事は1つの通信の取り決めである。版を上げるときは、頼みの形と返事の形を同じ版で直す。

use blitz_editor_core::{保存の形の版の確認Error, 保存の形の版の番号, 読める保存の形の版の範囲};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::エディターの利用者ごとの設定def::版確認用の保存の形;

/// 前に出す頼みの通信が読める保存の形の版の範囲。頼みの形と返事の形の両方がこの定数を使う。
pub(super) const 読める版: 読める保存の形の版の範囲 = 読める保存の形の版の範囲::new(保存の形の版の番号::new(1), 保存の形の版の番号::new(1));

/// 改行を含まない1行の内容から、版を先に確かめて形を読む。読める範囲の外の版なら、残りを読まずに版で断る。
pub(super) fn try_parse版つきの内容<形, 失敗>(内容: &[u8]) -> Result<形, 失敗>
where
    形: DeserializeOwned,
    失敗: From<serde_json::Error> + From<保存の形の版の確認Error>,
{
    let 版だけ = 版確認用の保存の形::try_from内容(内容)?;
    読める版.check読める版(版だけ.版())?;
    Ok(serde_json::from_slice(内容)?)
}

/// 形を、末尾に改行を付けた1行のJSONにする。
pub(super) fn try_to1行(形: &impl Serialize) -> serde_json::Result<Vec<u8>> {
    let mut 行 = serde_json::to_vec(形)?;
    行.push(b'\n');
    Ok(行)
}
