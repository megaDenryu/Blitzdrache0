use std::collections::BTreeMap;

use crate::{アセットの要約, アセットの識別子};

/// アセットの要約の表とは、アセットの識別子から要約への対応のことである。開いているファイルの答えが保存した要約に優先する。
#[derive(Debug, Clone)]
pub struct アセットの要約の表 {
    要約map: BTreeMap<アセットの識別子, アセットの要約>,
}

impl アセットの要約の表 {
    pub(crate) fn from保存した要約と開いている要約(
        保存した要約: impl IntoIterator<Item = (アセットの識別子, アセットの要約)>,
        開いている要約: impl IntoIterator<Item = (アセットの識別子, Option<アセットの要約>)>,
    ) -> Self {
        let mut 要約map: BTreeMap<_, _> = 保存した要約.into_iter().collect();
        for (識別子, 要約) in 開いている要約 {
            match 要約 {
                Some(要約) => {
                    要約map.insert(識別子, 要約);
                }
                None => {
                    要約map.remove(&識別子);
                }
            }
        }
        Self { 要約map }
    }

    /// 指定したアセットの要約を借りる。
    pub fn find要約(&self, 識別子: アセットの識別子) -> Option<&アセットの要約> {
        self.要約map.get(&識別子)
    }

    /// 要約のあるアセットの識別子と要約を、識別子の順に並べる。
    pub fn iter要約(&self) -> impl Iterator<Item = (アセットの識別子, &アセットの要約)> {
        self.要約map.iter().map(|(&識別子, 要約)| (識別子, 要約))
    }
}
