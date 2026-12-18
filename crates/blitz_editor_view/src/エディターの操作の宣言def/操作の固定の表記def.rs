//! @explain 操作の固定の表記: 宣言から一度だけ作るショートカットと、固定の文言へショートカットを添えた説明。
use crate::{エディターの操作の一覧, エディターの操作の宣言, ショートカットの組, 操作の表示の文言};
use blitz_design::{MValueObject, M不変Data};
use std::sync::OnceLock;

#[derive(Clone, PartialEq)]
pub(crate) struct 操作の固定の表記 {
    文言: 操作の表示の文言,
    ショートカット: ショートカットの組,
    ショートカットの表記: String,
    ボタンの説明: Option<String>,
}
impl M不変Data for 操作の固定の表記 {}
impl MValueObject for 操作の固定の表記 {}
impl 操作の固定の表記 {
    pub(crate) fn find宣言の表記(宣言: &エディターの操作の宣言) -> Option<&'static Self> {
        // @purpose 宣言は変わらないため、表示の値も全画面で共有し、一度だけ組み立てる。
        static 全部の表記: OnceLock<Vec<操作の固定の表記>> = OnceLock::new();
        全部の表記.get_or_init(|| エディターの操作の一覧.iter().map(Self::from宣言).collect()).iter().find(|表記| 表記.宣言に合うか(宣言))
    }
    fn from宣言(宣言: &エディターの操作の宣言) -> Self {
        let ショートカットの表記 = 宣言.ショートカット().iterショートカットキー().map(|キー| キー.表記()).collect::<Vec<_>>().join(" / ");
        let ボタンの説明 = 宣言.文言().固定の名前と説明().map(|(_, 説明)| {
            if ショートカットの表記.is_empty() {
                説明.to_string()
            } else {
                format!("{説明} ({ショートカットの表記})")
            }
        });
        Self {
            文言: 宣言.文言(),
            ショートカット: 宣言.ショートカット(),
            ショートカットの表記,
            ボタンの説明,
        }
    }
    fn 宣言に合うか(&self, 宣言: &エディターの操作の宣言) -> bool {
        self.文言 == 宣言.文言() && self.ショートカット == 宣言.ショートカット()
    }
    pub(crate) fn ショートカットの表記(&self) -> &str {
        &self.ショートカットの表記
    }
    pub(crate) fn ボタンの説明(&self) -> Option<&str> {
        self.ボタンの説明.as_deref()
    }
}
