//! @explain @contract 形式バージョン1の内容を順に読み、確保前に件数を確認してから骨格の実行用の形を構築する。

use super::super::scene::bytes::読取位置;
use super::super::scene::要素の読み取り::{try_クリップを読む, try_ジョイントを読む, クリップ最小長, ジョイント最小長};
use super::骨格の実行時形式の読み書きError;
use crate::asset::{クリップの番号, 番号付きの関節, 番号付きクリップ, 骨の番号, 骨格の実行用の形};

// @explain 関節1件は骨の番号のu32と、シーンのスキンのジョイント1件である。
const 関節の最小長: usize = size_of::<u32>() + ジョイント最小長;
// @explain クリップ1件はクリップの番号のu32と、シーンのアニメーションのクリップ1件である。
const 番号付きクリップの最小長: usize = size_of::<u32>() + クリップ最小長;

pub(super) fn try_骨格の内容を読む(内容: &[u8]) -> Result<骨格の実行用の形, 骨格の実行時形式の読み書きError> {
    let mut 入力 = 読取位置::new(内容);
    let 関節数 = 入力.try_件数(関節の最小長)?;
    let mut 関節list = Vec::with_capacity(関節数);
    for 関節添字 in 0..関節数 {
        let 番号 = 骨の番号::new(入力.try_u32()?);
        関節list.push(番号付きの関節::new(番号, try_ジョイントを読む(&mut 入力, 関節添字)?));
    }
    let クリップ数 = 入力.try_件数(番号付きクリップの最小長)?;
    let mut クリップlist = Vec::with_capacity(クリップ数);
    for _ in 0..クリップ数 {
        let 番号 = クリップの番号::new(入力.try_u32()?);
        クリップlist.push(番号付きクリップ::new(番号, try_クリップを読む(&mut 入力, 関節数)?));
    }
    入力.check完了()?;
    Ok(骨格の実行用の形::try_new(関節list, クリップlist)?)
}
