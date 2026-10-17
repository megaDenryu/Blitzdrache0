//! 画面に出す名前: 配置情報が持つ、一覧とインスペクターに出す表示用の文字列。重複してよく、物を探す手がかりにしない。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「最小契約」の6。

use blitz_design::{MValueObject, M不変Data};

use crate::配置情報の値の生成Error;

/// 画面に出す名前とは、空でなく、64文字以下で、制御文字を含まない、表示用の文字列のことである。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct 画面に出す名前(String);

impl M不変Data for 画面に出す名前 {}
impl MValueObject for 画面に出す名前 {}

impl 画面に出す名前 {
    /// 名前が持てる最大の文字数。
    pub const 最大の文字数: usize = 64;

    /// 空でなく、最大の文字数以下で、制御文字を含まないことを確かめて作る。
    pub fn try_new(名前: String) -> Result<Self, 配置情報の値の生成Error> {
        if 名前.is_empty() {
            return Err(配置情報の値の生成Error::名前が空);
        }
        let 文字数 = 名前.chars().count();
        if 文字数 > Self::最大の文字数 {
            return Err(配置情報の値の生成Error::名前が長すぎる { 文字数 });
        }
        if 名前.chars().any(char::is_control) {
            return Err(配置情報の値の生成Error::名前が制御文字を含む);
        }
        Ok(Self(名前))
    }

    /// 名前の文字列。
    pub fn 表記(&self) -> &str {
        &self.0
    }
}
