//! 容れ物としては読めるが、棚の定義と食い違う・部品が足りない一式を、書く前に拒む。

use super::{見た目の書き出し先, 配布する見た目のreadError};
use crate::{動物定義, 建物外形定義};
use blitz_editor_core::アセットの識別子;
use blitz_prefab_editing_core::プレハブ;
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct 一式の照合 {
    読んだもの: BTreeSet<アセットの識別子>,
    必要な部品: BTreeSet<アセットの識別子>,
    場所: BTreeSet<String>,
}

impl 一式の照合 {
    pub(super) fn try_照合する(&mut self, 名前: &str, プレハブ: &プレハブ) -> Result<見た目の書き出し先, 配布する見た目のreadError> {
        let 識別子 = プレハブ.アセットの識別子();
        let 参照先 = プレハブ.参照先のアセットの識別子set();
        if !self.読んだもの.insert(識別子) {
            return Err(配布する見た目のreadError::識別子の重なり(名前.to_owned()));
        }
        let 壊れている = || 配布する見た目のreadError::定義と合わない(名前.to_owned());
        for 定義 in 建物外形定義::置ける建物の一覧() {
            if 定義.見た目のプレハブのアセットの識別子() == 識別子 {
                if 定義.表示名() != 名前 || 参照先.is_empty() {
                    return Err(壊れている());
                }
                self.必要な部品.extend(参照先);
                return Ok(見た目の書き出し先::定義);
            }
        }
        if !参照先.is_empty() || !プレハブ.木().calc先行順の識別子list().into_iter().any(|物| プレハブ.findゲームオブジェクトの映している形(物).is_some()) {
            return Err(壊れている());
        }
        for 定義 in 動物定義::置ける動物の一覧() {
            if 定義.見た目のプレハブのアセットの識別子() == 識別子 {
                if 定義.表示名() != 名前 {
                    return Err(壊れている());
                }
                return Ok(見た目の書き出し先::定義);
            }
        }
        Ok(見た目の書き出し先::部品)
    }

    pub(super) fn check場所の重なり(&mut self, 表記: &str) -> Result<(), 配布する見た目のreadError> {
        if !self.場所.insert(表記.to_lowercase()) {
            return Err(配布する見た目のreadError::場所の重なり(表記.to_owned()));
        }
        Ok(())
    }

    pub(super) fn check過不足(self) -> Result<(), 配布する見た目のreadError> {
        // 定義同士の重なりと、部品が定義を指す循環も拒む。
        let mut 必要なもの = self.必要な部品;
        let 建物 = 建物外形定義::置ける建物の一覧().into_iter().map(|定義| 定義.見た目のプレハブのアセットの識別子());
        let 動物 = 動物定義::置ける動物の一覧().into_iter().map(|定義| 定義.見た目のプレハブのアセットの識別子());
        if !建物.chain(動物).all(|識別子| 必要なもの.insert(識別子)) || 必要なもの != self.読んだもの {
            return Err(配布する見た目のreadError::一式の不一致);
        }
        Ok(())
    }
}
