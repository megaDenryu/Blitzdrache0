//! @explain `章List` へ入る章の識別子とブロックの識別子が、残る章と重ならないことを確認する。

use std::collections::HashSet;

use crate::{ブロック, ブロック識別子, 物語帳のコマンドの確認Error, 章};

// @explain 元の章にあった識別子は確認済みなので、増えた識別子だけを残る章と照らす。
pub(super) fn check入る章の重なり<'章list>(残る章: impl Iterator<Item = &'章list 章> + Clone, 元の章: Option<&章>, 入る章: &章) -> Result<(), 物語帳のコマンドの確認Error> {
    if 残る章.clone().any(|章| 章.識別子() == 入る章.識別子()) {
        return Err(物語帳のコマンドの確認Error::新しい章識別子が重複 { 識別子: 入る章.識別子().clone() });
    }
    let 元のブロック: HashSet<&ブロック識別子> = 元の章.into_iter().flat_map(|章| 章.本文().ブロックlist()).map(ブロック::識別子).collect();
    let mut 使用済み = HashSet::new();
    for ブロック in 入る章.本文().ブロックlist() {
        if !使用済み.insert(ブロック.識別子()) {
            return Err(物語帳のコマンドの確認Error::新しいブロック識別子が重複 { 識別子: ブロック.識別子().clone() });
        }
    }
    使用済み.retain(|識別子| !元のブロック.contains(*識別子));
    if 使用済み.is_empty() {
        return Ok(());
    }
    let 重なったブロック = 残る章.flat_map(|章| 章.本文().ブロックlist()).find(|ブロック| 使用済み.contains(ブロック.識別子()));
    match 重なったブロック {
        Some(ブロック) => Err(物語帳のコマンドの確認Error::新しいブロック識別子が重複 { 識別子: ブロック.識別子().clone() }),
        None => Ok(()),
    }
}
