//! 建物の識別子: チャンクに置いた建物1件を、そのチャンクの中で見分ける名前。
//! 置くときは `<建物定義の識別子>_<番号>` にし、番号はそのチャンクで使っていない最小の番号にする。ブラウザ版は時刻を名前に入れるが、時刻はやり直しの結果を変えるため使わない。
//! 保存の形から読んだ名前は、この形でなくても空でなければ受け入れる。
//! 参照: `_doc/設計/ネイティブ版エディターの使い方.md`「4.6 建物」。

use std::fmt;

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

use crate::{チャンク座標, 建物の確認Error, 建物定義の識別子};

/// 建物の識別子とは、建物1件を世界の中で見分ける、空でない名前のことである。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct 建物の識別子(String);

impl M不変Data for 建物の識別子 {}
impl MValueObject for 建物の識別子 {}
impl MEntityIdentifier for 建物の識別子 {}

impl 建物の識別子 {
    /// 名前が空でないことを確かめて作る。
    pub fn try_new(名前: String) -> Result<Self, 建物の確認Error> {
        if 名前.is_empty() {
            return Err(建物の確認Error::識別子が空);
        }
        Ok(Self(名前))
    }

    /// 建物定義の識別子と番号とチャンクの座標から `<建物定義の識別子>_<番号>_<東西の番号>_<南北の番号>` の名前を作る。
    pub fn from定義と番号とチャンク(定義: 建物定義の識別子, 番号: u32, チャンク: チャンク座標) -> Self {
        Self(format!("{}_{番号}_{}_{}", 定義.表記(), チャンク.東西の番号(), チャンク.南北の番号()))
    }

    /// 旧い識別子(版1の建物の区画が持つ、チャンクの中だけで見分ける名前)に、チャンクの座標を `_<東西の番号>_<南北の番号>` として付けた名前を作る。版1の区画を読むときに使う。
    pub fn from旧い識別子とチャンク(旧い識別子: &str, チャンク: チャンク座標) -> Self {
        Self(format!("{旧い識別子}_{}_{}", チャンク.東西の番号(), チャンク.南北の番号()))
    }

    /// 名前の表記。保存の形へ書くときと、パネルに出すときに使う。
    pub fn 表記(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for 建物の識別子 {
    fn fmt(&self, 書き出し先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き出し先, "{}", self.0)
    }
}
