//! 見た目のモデルの名前: 動物定義が指す、見た目のモデルのファイルの名前(`Fox.glb`)。
//! エディターは名前だけを持ち、モデルを読まない。エディターが実行時アセットを読む置き場が決まるまで、エディターは動物を外接箱の箱で描くためである(判断9)。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「動物」の1と7。

use blitz_design::{MValueObject, M不変Data};

/// 見た目のモデルの名前とは、動物定義が指す見た目のモデルのファイルの名前のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 見た目のモデルの名前(&'static str);

impl M不変Data for 見た目のモデルの名前 {}
impl MValueObject for 見た目のモデルの名前 {}

impl 見た目のモデルの名前 {
    // 表の行の名前から作る。置ける動物定義の表の定数だけが呼ぶ。
    pub(crate) const fn from表の名前(名前: &'static str) -> Self {
        Self(名前)
    }

    /// ファイルの名前の表記。
    pub fn 表記(&self) -> &'static str {
        self.0
    }
}
