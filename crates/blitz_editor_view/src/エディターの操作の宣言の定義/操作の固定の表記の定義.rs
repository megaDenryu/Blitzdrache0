//! 操作の固定の表記: 宣言から一度だけ作る近道と、固定の文言へ近道を添えた説明。
use crate::{エディターの操作の一覧, エディターの操作の宣言, 操作の表示の文言, 近道の組};
use blitz_design::{MValueObject, M不変Data};
use std::sync::OnceLock;

#[derive(Clone, PartialEq)]
pub(crate) struct 操作の固定の表記 {
    文言: 操作の表示の文言,
    近道: 近道の組,
    近道の表記: String,
    ボタンの説明: Option<String>,
}
impl M不変Data for 操作の固定の表記 {}
impl MValueObject for 操作の固定の表記 {}
impl 操作の固定の表記 {
    pub(crate) fn 宣言から読む(宣言: &エディターの操作の宣言) -> Option<&'static Self> {
        // 宣言は変わらないため、表示の値も全画面で共有し、一度だけ組み立てる。
        static 全部の表記: OnceLock<Vec<操作の固定の表記>> = OnceLock::new();
        全部の表記.get_or_init(|| エディターの操作の一覧.iter().map(Self::近道と説明を作る).collect()).iter().find(|表記| 表記.宣言に合うか(宣言))
    }
    fn 近道と説明を作る(宣言: &エディターの操作の宣言) -> Self {
        let 近道の表記 = 宣言.近道().並べる().map(|キー| キー.表記()).collect::<Vec<_>>().join(" / ");
        let ボタンの説明 = 宣言.文言().固定の名前と説明().map(|(_, 説明)| if 近道の表記.is_empty() { 説明.to_string() } else { format!("{説明} ({近道の表記})") });
        Self {
            文言: 宣言.文言(),
            近道: 宣言.近道(),
            近道の表記,
            ボタンの説明,
        }
    }
    fn 宣言に合うか(&self, 宣言: &エディターの操作の宣言) -> bool {
        self.文言 == 宣言.文言() && self.近道 == 宣言.近道()
    }
    pub(crate) fn 近道の表記(&self) -> &str {
        &self.近道の表記
    }
    pub(crate) fn ボタンの説明(&self) -> Option<&str> {
        self.ボタンの説明.as_deref()
    }
}
