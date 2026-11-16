//! 前に出す頼みと返事が共有する、1行のJSONの通信の取り決め。読み書きするバージョン(定数1つ)と、バージョンを確かめてから読む手続きと、改行を付けて書く手続きを持つ。
//! 頼みと返事は1つの通信の取り決めである。開発バージョンを上げるときは、頼みの形と返事の形を同じバージョンで直す。

use blitz_editor_core::{保存の形のバージョン, 保存の形のバージョンの確認Error, 読み書きする保存の形のバージョン};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::エディターの利用者ごとの設定def::バージョン確認用の保存の形;

/// 前に出す頼みの通信が読み書きする保存の形のバージョン。頼みの形と返事の形の両方がこの定数を使う。
pub(super) const 読み書きするバージョン: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::new(保存の形のバージョン::new(0, 0));

/// 改行を含まない1行の内容から、バージョンを先に確かめて形を読む。組が違えば、残りを読まずにバージョンで断る。
pub(super) fn try_parseバージョンつきの内容<形, 失敗>(内容: &[u8]) -> Result<形, 失敗>
where
    形: DeserializeOwned,
    失敗: From<serde_json::Error> + From<保存の形のバージョンの確認Error>,
{
    let バージョンだけ = バージョン確認用の保存の形::try_from内容(内容)?;
    読み書きするバージョン.check読めるか(バージョンだけ.バージョン())?;
    Ok(serde_json::from_slice(内容)?)
}

/// 形を、末尾に改行を付けた1行のJSONにする。
pub(super) fn try_to1行(形: &impl Serialize) -> serde_json::Result<Vec<u8>> {
    let mut 行 = serde_json::to_vec(形)?;
    行.push(b'\n');
    Ok(行)
}
